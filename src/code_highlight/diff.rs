use crate::{classes::diff as css, dom, theme::*};
use leptos::prelude::*;
use similar::{ChangeTag, DiffTag, TextDiff};
use std::collections::HashMap;
use std::ops::Range;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Line {
    old: Option<usize>,
    new: Option<usize>,
    text: String,
    fragments: Vec<(bool, String)>,
}
impl Line {
    fn new(i: Option<usize>, j: Option<usize>, text: &str) -> Self {
        let text = if let Some(s) = text.strip_suffix('\n') {
            s.strip_suffix('\r').unwrap_or(s)
        } else {
            text
        };
        Self {
            old: i.map(|v| v + 1),
            new: j.map(|v| v + 1),
            text: text.into(),
            fragments: Vec::new(),
        }
    }
    fn push(&mut self, changed: bool, text: &str) {
        if let Some((last, t)) = self.fragments.last_mut()
            && *last == changed
        {
            t.push_str(text);
        } else {
            self.fragments.push((changed, text.to_owned()));
        }
    }
    fn change(&self) -> ChangeTag {
        if self.old.is_none() {
            ChangeTag::Insert
        } else if self.new.is_none() {
            ChangeTag::Delete
        } else {
            ChangeTag::Equal
        }
    }
}
#[derive(Clone, Debug)]
struct DiffRow {
    left: Option<Line>,
    right: Option<Line>,
}
impl DiffRow {
    fn changed(&self) -> bool {
        self.left
            .as_ref()
            .is_none_or(|line| line.change() != ChangeTag::Equal)
    }
}

fn similar_lines(before: &str, after: &str) -> bool {
    if before.is_empty() || after.is_empty() {
        return false;
    }
    let (a, b) = (before.trim(), after.trim());
    let mut count = HashMap::new();
    for c in a.chars() {
        *count.entry(c).or_insert(0usize) += 1;
    }
    let mut shared = 0;
    for c in b.chars() {
        if let Some(n) = count.get_mut(&c)
            && *n > 0
        {
            *n -= 1;
            shared += 1;
        }
    }
    shared * 5 >= a.encode_utf16().count() + b.encode_utf16().count()
}
fn words(text: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut start = 0;
    let mut last = 0;
    for (i, ch) in text.char_indices() {
        let kind = if ch.is_alphanumeric() || ch == '_' {
            1
        } else if ch.is_whitespace() {
            2
        } else {
            3
        };
        if i != 0 && (last != kind || kind == 3) {
            result.push(&text[start..i]);
            start = i;
        }
        last = kind;
    }
    if start < text.len() {
        result.push(&text[start..]);
    }
    result
}
fn compare_pair(old: &mut Line, new: &mut Line, method: &str) {
    if method == "lines" || !similar_lines(&old.text, &new.text) {
        return;
    }
    let parts = {
        let diff = if method == "chars" {
            TextDiff::from_chars(old.text.as_str(), new.text.as_str())
        } else {
            TextDiff::from_slices(&words(&old.text), &words(&new.text))
        };
        diff.iter_all_changes()
            .map(|c| (c.tag(), c.value().to_owned()))
            .collect::<Vec<_>>()
    };
    for (tag, part) in parts {
        if tag != ChangeTag::Insert {
            old.push(tag == ChangeTag::Delete, &part);
        }
        if tag != ChangeTag::Delete {
            new.push(tag == ChangeTag::Insert, &part);
        }
    }
}
fn diff_rows(before: &str, after: &str, method: &str, split: bool) -> Vec<DiffRow> {
    let mut rows = Vec::new();
    let original = before.split_inclusive('\n').collect::<Vec<_>>();
    let current = after.split_inclusive('\n').collect::<Vec<_>>();
    let diff = TextDiff::from_slices(&original, &current);
    for op in diff.ops() {
        let (kind, old, new) = op.as_tag_tuple();
        if kind == DiffTag::Equal {
            for (i, j) in old.zip(new) {
                let line = Line::new(Some(i), Some(j), original[i]);
                rows.push(DiffRow {
                    right: split.then(|| line.clone()),
                    left: Some(line),
                });
            }
        } else {
            let mut removed: Vec<_> = old.map(|i| Line::new(Some(i), None, original[i])).collect();
            let mut added: Vec<_> = new.map(|j| Line::new(None, Some(j), current[j])).collect();
            for (a, b) in removed.iter_mut().zip(added.iter_mut()) {
                compare_pair(a, b, method);
            }
            if split {
                let count = removed.len().max(added.len());
                let (mut a, mut b) = (removed.into_iter(), added.into_iter());
                rows.extend((0..count).map(|_| DiffRow {
                    left: a.next(),
                    right: b.next(),
                }));
            } else {
                rows.extend(removed.into_iter().chain(added).map(|l| DiffRow {
                    left: Some(l),
                    right: None,
                }));
            }
        }
    }
    rows
}
fn hidden_groups(rows: &[DiffRow], context: usize) -> Vec<Range<usize>> {
    let mut groups = Vec::new();
    if context == usize::MAX {
        return groups;
    }
    let mut end = 0;
    for (i, _) in rows.iter().enumerate().filter(|(_, r)| r.changed()) {
        let from = i.saturating_sub(context);
        if from > end {
            groups.push(end..from);
        }
        end = i.saturating_add(1).saturating_add(context);
    }
    if end > 0 && end < rows.len() {
        groups.push(end..rows.len());
    }
    groups
}

#[derive(Clone, Copy)]
struct Render {
    styles: StoredValue<Styles>,
    numbers: bool,
    split: bool,
    expand_label: fn(usize) -> String,
}
impl Render {
    fn class(self, part: &str, base: &str) -> String {
        self.styles.with_value(|s| s.classes(part, base))
    }
    fn css(self, part: &str) -> String {
        self.styles.with_value(|s| s.css(part, ""))
    }
    fn cells(self, line: Option<&Line>, right: bool) -> AnyView {
        let (extra, marker, highlight) = match line.map(Line::change) {
            Some(ChangeTag::Delete) => (
                self.class("removedLine", css::REMOVED_LINE),
                Some("- "),
                self.class("removedHighlight", css::REMOVED_HIGHLIGHT),
            ),
            Some(ChangeTag::Insert) => (
                self.class("addedLine", css::ADDED_LINE),
                Some("+ "),
                self.class("addedHighlight", css::ADDED_HIGHLIGHT),
            ),
            Some(ChangeTag::Equal) => (
                self.class("unchangedLine", "mantine-Diff-unchangedLine"),
                None,
                String::new(),
            ),
            None => (String::new(), None, String::new()),
        };
        let number = |current: bool| {
            let n = line.and_then(|l| if current { l.new } else { l.old });
            view! {<td class=join(&[&self.class("lineNumber",css::LINE_NUMBER),&extra]) style=self.css("lineNumber")>{n}</td>}
        };
        let content = line.map(|l| {
            if l.fragments.is_empty() {
                if l.text.is_empty() {
                    "\n".to_string()
                } else {
                    l.text.clone()
                }
                .into_any()
            } else {
                l.fragments
                    .iter()
                    .map(|(changed, part)| {
                        if *changed {
                            view! {<mark class=highlight.clone()>{part.clone()}</mark>}.into_any()
                        } else {
                            view! {<span>{part.clone()}</span>}.into_any()
                        }
                    })
                    .collect_view()
                    .into_any()
            }
        });
        view!{
            {(self.numbers&&!right).then(||number(false))}
            {(self.numbers&&(!self.split||right)).then(||number(true))}
            <td class=join(&[&self.class("content",css::CONTENT),&extra]) style=self.css("content")>
                {marker.map(|s|view!{<span class=self.class("changeMarker",css::CHANGE_MARKER)>{s}</span>})}
                {content}
            </td>
        }.into_any()
    }
    fn row(self, row: &DiffRow, section: Option<usize>) -> AnyView {
        view!{<tr class=self.class("row",css::ROW) data-section=section tabindex=section.map(|_|-1) style=self.css("row")>
            {self.cells(row.left.as_ref(),false)}
            {self.split.then(||view!{<td class=self.class("splitDivider",css::SPLIT_DIVIDER)></td>
                {self.cells(row.right.as_ref(),true)}})}
        </tr>}.into_any()
    }
    fn section(
        self,
        rows: Vec<DiffRow>,
        index: usize,
        table: NodeRef<leptos::html::Table>,
    ) -> AnyView {
        let expanded = RwSignal::new(false);
        let colspan = if self.split {
            if self.numbers { 5 } else { 3 }
        } else if self.numbers {
            3
        } else {
            1
        };
        let open = move |_| {
            expanded.set(true);
            request_animation_frame(move || {
                if let Some(Some(t)) = table.try_get_untracked()
                    && let Ok(Some(first)) = t.query_selector(&format!("[data-section='{index}']"))
                {
                    dom::focus(&first);
                }
            });
        };
        (move||if expanded.get(){
            rows.iter().enumerate().map(|(i,row)|self.row(row,(i==0).then_some(index))).collect_view().into_any()
        }else{view!{<tr class=self.class("row",css::ROW)><td colspan=colspan>
            <button type="button" class=self.class("expandControl",&join(&["mantine-focus-auto",css::EXPAND_CONTROL]))
                style=self.css("expandControl") on:click=open>{(self.expand_label)(rows.len())}</button>
        </td></tr>}.into_any()}).into_any()
    }
}

#[component]
pub fn Diff(
    #[prop(into)] previous_value: Signal<String>,
    #[prop(into)] current_value: Signal<String>,
    #[prop(default = "unified")] mode: &'static str,
    #[prop(default = "words")] diff_method: &'static str,
    #[prop(default=usize::MAX)] context_lines: usize,
    #[prop(default = true)] with_line_numbers: bool,
    #[prop(default="teal".into(),into)] add_color: String,
    #[prop(default="red".into(),into)] remove_color: String,
    #[prop(default=|n|format!("Show {n} hidden line{}",if n==1{""}else{"s"}))]
    expand_label: fn(usize) -> String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let mut vars = String::new();
    for (name, ink, default) in [("add", add_color, "teal"), ("remove", remove_color, "red")] {
        if ink != default {
            let ink = color(&ink);
            set(
                &mut vars,
                &format!("--diff-{name}-color"),
                &alpha(&ink, 0.1),
            );
            set(
                &mut vars,
                &format!("--diff-{name}-highlight-color"),
                &alpha(&ink, 0.25),
            );
        }
    }
    let split = mode == "split";
    let r = Render {
        styles: StoredValue::new(styles.resolve("Diff")),
        numbers: with_line_numbers,
        split,
        expand_label,
    };
    let table = NodeRef::<leptos::html::Table>::new();
    let body = move || {
        let rows = diff_rows(
            &previous_value.get(),
            &current_value.get(),
            diff_method,
            split,
        );
        let mut result = Vec::new();
        let mut shown = 0;
        for (section, hidden) in hidden_groups(&rows, context_lines).into_iter().enumerate() {
            result.extend(rows[shown..hidden.start].iter().map(|row| r.row(row, None)));
            shown = hidden.end;
            result.push(r.section(rows[hidden].to_vec(), section, table));
        }
        result.extend(rows[shown..].iter().map(|row| r.row(row, None)));
        result
    };
    view! {<div class=r.class("root",css::ROOT) style=r.styles.with_value(|s|s.css("root",&vars)) data-split=flag(split)>
        <table class=r.class("table",css::TABLE) node_ref=table style=r.css("table")><tbody>{body}</tbody></table>
    </div>}
}
