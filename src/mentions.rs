use crate::{
    classes::{combobox as cb, input as ic, mentions as css},
    combobox::{ComboboxStore, dropdown},
    input::{Choice, Field},
    theme::*,
};
use leptos::prelude::*;
use std::ops::Range;
use wasm_bindgen::JsCast;
use web_sys::{HtmlInputElement, HtmlTextAreaElement};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionPattern {
    pub trigger: String,
    pub markup: String,
    pub with_trigger: bool,
}
impl Default for MentionPattern {
    fn default() -> Self {
        Self::new("@")
    }
}
impl MentionPattern {
    pub fn new(trigger: impl Into<String>) -> Self {
        let trigger = trigger.into();
        Self {
            markup: format!("{trigger}[__display__](__id__)"),
            trigger,
            with_trigger: false,
        }
    }
    pub fn serialize(&self, id: &str, label: &str) -> String {
        let mut rest = self.markup.as_str();
        let mut out = String::new();
        for (token, is_id) in self.fields() {
            let (before, after) = rest.split_once(token).unwrap();
            out.push_str(before);
            out.push_str(if is_id { id } else { label });
            rest = after;
        }
        out.push_str(rest);
        out
    }
    fn fields(&self) -> Vec<(&'static str, bool)> {
        let mut fields = Vec::new();
        for (key, is_id) in [("__display__", false), ("__id__", true)] {
            if let Some(offset) = self.markup.find(key) {
                fields.push((offset, key, is_id));
            }
        }
        fields.sort_by_key(|item| item.0);
        fields
            .into_iter()
            .map(|(_, key, is_id)| (key, is_id))
            .collect()
    }
    fn next(&self, s: &str) -> Option<(Range<usize>, String, String)> {
        let fields = self.fields();
        let (key, is_id) = *fields.first()?;
        let (prefix, tail) = self.markup.split_once(key)?;
        let split = fields.get(1).and_then(|(key, _)| tail.split_once(key));
        let take = |rest: &str, marker: &str| {
            let first = rest.chars().next()?.len_utf8();
            rest[first..].find(marker).map(|len| len + first)
        };
        for (start, _) in s.match_indices(prefix) {
            let from = start + prefix.len();
            let rest = s[from..].split('\n').next()?;
            let (middle, suffix) = split.unwrap_or((tail, ""));
            let Some(n) = take(rest, middle) else {
                continue;
            };
            let first = &rest[..n];
            let mut len = n + middle.len();
            let second = if split.is_some() {
                let remain = &rest[len..];
                let Some(k) = take(remain, suffix) else {
                    continue;
                };
                len += k + suffix.len();
                &remain[..k]
            } else {
                first
            };
            let (id, label) = if is_id {
                (first, second)
            } else {
                (second, first)
            };
            return Some((start..from + len, id.to_owned(), label.to_owned()));
        }
        None
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionOccurrence {
    pub source: usize,
    pub id: String,
    pub display: String,
    pub trigger: String,
    pub markup_range: Range<usize>,
    pub text_range: Range<usize>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionText {
    pub value: String,
    pub text: String,
    pub mentions: Vec<MentionOccurrence>,
}
impl MentionText {
    pub fn parse(value: &str, sources: &[MentionPattern]) -> Self {
        let mut cursor = 0;
        let mut text = String::new();
        let mut mentions = Vec::new();
        while cursor < value.len() {
            let Some((source, (r, id, display))) = sources
                .iter()
                .enumerate()
                .filter_map(|(i, p)| p.next(&value[cursor..]).map(|m| (i, m)))
                .min_by_key(|(_, m)| m.0.start)
            else {
                break;
            };
            let markup_range = cursor + r.start..cursor + r.end;
            let p = &sources[source];
            text.push_str(&value[cursor..markup_range.start]);
            let start = text.len();
            if p.with_trigger {
                text.push_str(&p.trigger);
            }
            text.push_str(&display);
            cursor = markup_range.end;
            mentions.push(MentionOccurrence {
                source,
                id,
                display,
                trigger: p.trigger.clone(),
                markup_range,
                text_range: start..text.len(),
            });
        }
        text.push_str(&value[cursor..]);
        Self {
            value: value.to_owned(),
            text,
            mentions,
        }
    }
    pub fn id_text(&self, sources: &[MentionPattern]) -> String {
        let mut s = String::new();
        let mut end = 0;
        for m in &self.mentions {
            s.push_str(&self.value[end..m.markup_range.start]);
            if sources[m.source].with_trigger {
                s.push_str(&m.trigger);
            }
            s.push_str(&m.id);
            end = m.markup_range.end;
        }
        s.push_str(&self.value[end..]);
        s
    }
    fn expand(&self, mut range: Range<usize>) -> Range<usize> {
        for item in &self.mentions {
            if item.text_range.start < range.end && item.text_range.end > range.start {
                range.start = range.start.min(item.text_range.start);
                range.end = range.end.max(item.text_range.end);
            }
        }
        range
    }
    fn offset(&self, index: usize, end: bool) -> usize {
        let (mut plain, mut markup) = (0, 0);
        for item in &self.mentions {
            if index <= item.text_range.start {
                break;
            }
            if index < item.text_range.end {
                return if end {
                    item.markup_range.end
                } else {
                    item.markup_range.start
                };
            }
            plain = item.text_range.end;
            markup = item.markup_range.end;
        }
        markup + index - plain
    }
    pub fn replace(&self, range: Range<usize>, insert: &str) -> String {
        let left = self.offset(range.start, false);
        let right = self.offset(range.end, true);
        format!("{}{insert}{}", &self.value[..left], &self.value[right..])
    }
    pub fn apply_change(&self, edited: &str) -> String {
        if self.text == edited {
            return self.value.clone();
        }
        let common = self
            .text
            .chars()
            .zip(edited.chars())
            .take_while(|(x, y)| x == y)
            .map(|(c, _)| c.len_utf8())
            .sum::<usize>();
        let suffix = self.text[common..]
            .chars()
            .rev()
            .zip(edited[common..].chars().rev())
            .take_while(|(x, y)| x == y)
            .map(|(c, _)| c.len_utf8())
            .sum::<usize>();
        self.replace(
            common..self.text.len() - suffix,
            &edited[common..edited.len() - suffix],
        )
    }
}
pub fn get_mentions(value: &str, sources: &[MentionPattern]) -> Vec<MentionOccurrence> {
    MentionText::parse(value, sources).mentions
}

#[slot]
pub struct Mention {
    #[prop(into)]
    pub data: Signal<Vec<Choice>>,
    #[prop(optional, into)]
    pub trigger: Option<String>,
    #[prop(optional, into)]
    pub markup: Option<String>,
    #[prop(optional)]
    pub with_trigger: bool,
    #[prop(optional)]
    pub allow_space_in_query: bool,
    #[prop(optional)]
    pub append_space_on_add: bool,
    #[prop(optional)]
    pub on_add: Option<Callback<Choice>>,
    #[prop(optional)]
    pub on_query_change: Option<Callback<String>>,
    #[prop(optional)]
    pub render_suggestion: Option<Callback<Choice, AnyView>>,
}

#[derive(Clone, Debug, PartialEq)]
struct Query {
    source: usize,
    range: Range<usize>,
    text: String,
}

fn detect_query(
    parsed: &MentionText,
    caret: usize,
    patterns: &[MentionPattern],
    allows: impl Fn(usize) -> bool,
) -> Option<Query> {
    let prefix = parsed.text.get(..caret)?;
    patterns
        .iter()
        .enumerate()
        .filter_map(|(i, pattern)| {
            let trigger = pattern.trigger.as_str();
            if trigger.is_empty() {
                return None;
            }
            let start = prefix.rfind(trigger)?;
            if start > 0 && !prefix[..start].ends_with(char::is_whitespace) {
                return None;
            }
            let q = &prefix[start + trigger.len()..];
            if q.contains('\n')
                || (!allows(i) && q.contains(char::is_whitespace))
                || parsed
                    .mentions
                    .iter()
                    .any(|item| item.text_range.end > start && item.text_range.start < caret)
            {
                return None;
            }
            Some(Query {
                source: i,
                range: start..caret,
                text: q.into(),
            })
        })
        .max_by_key(|q| q.range.start)
}
fn byte_offset(text: &str, utf16: u32) -> usize {
    let mut offset = 0;
    for (i, ch) in text.char_indices() {
        offset += ch.len_utf16() as u32;
        if offset > utf16 {
            return i;
        }
    }
    text.len()
}

#[derive(Clone, Copy)]
struct MentionEditor {
    single: NodeRef<leptos::html::Input>,
    multi: NodeRef<leptos::html::Textarea>,
    mirror: NodeRef<leptos::html::Div>,
    anchor: NodeRef<leptos::html::Div>,
    value: RwSignal<String>,
    patterns: StoredValue<Vec<MentionPattern>>,
    parsed: Memo<MentionText>,
    sources: StoredValue<Vec<Mention>>,
    query: RwSignal<Option<Query>>,
    store: ComboboxStore,
    change: Option<Callback<String>>,
    composing: StoredValue<bool>,
    interactive: Signal<bool>,
    before: StoredValue<Option<Range<usize>>>,
}
impl MentionEditor {
    fn caret(self) -> u32 {
        self.single
            .get_untracked()
            .and_then(|el| el.selection_start().ok().flatten())
            .or_else(|| {
                self.multi
                    .get_untracked()
                    .and_then(|el| el.selection_start().ok().flatten())
            })
            .unwrap_or_default()
    }
    fn selection(self) -> Range<usize> {
        let start = self.caret();
        let end = self
            .single
            .get_untracked()
            .and_then(|el| el.selection_end().ok().flatten())
            .or_else(|| {
                self.multi
                    .get_untracked()
                    .and_then(|el| el.selection_end().ok().flatten())
            })
            .unwrap_or(start);
        self.parsed
            .with_untracked(|p| byte_offset(&p.text, start)..byte_offset(&p.text, end))
    }
    fn clipboard(self, e: web_sys::ClipboardEvent) {
        const MIME: &str = "application/x-mantine-mentions";
        let Some(data) = e.clipboard_data() else {
            return;
        };
        let parsed = self.parsed.get_untracked();
        let range = self.selection();
        let expanded = parsed.expand(range.clone());
        let action = e.type_();
        if action != "copy" && !self.interactive.get_untracked() {
            return;
        }
        if action == "paste" {
            let Ok(markup) = data.get_data(MIME) else {
                return;
            };
            if markup.is_empty() {
                return;
            }
            let normalize = |s: String| {
                let s = s.replace("\r\n", "\n").replace('\r', "\n");
                if self.single.get_untracked().is_some() {
                    s.replace('\n', " ")
                } else {
                    s
                }
            };
            let markup = normalize(markup);
            let insert = self.patterns.with_value(|s| MentionText::parse(&markup, s));
            if insert.text != normalize(data.get_data("text/plain").unwrap_or_default()) {
                return;
            }
            e.prevent_default();
            let offset = parsed.text[..expanded.start].encode_utf16().count()
                + insert.text.encode_utf16().count();
            self.commit(parsed.replace(expanded, &markup));
            self.restore(offset as u32);
            self.close();
            return;
        }
        if range.is_empty() {
            return;
        }
        let cut = action == "cut";
        let slice = if cut { expanded.clone() } else { range };
        e.prevent_default();
        let _ = data.set_data("text/plain", &parsed.text[slice.clone()]);
        if slice == expanded
            && parsed
                .mentions
                .iter()
                .any(|m| m.text_range.start >= slice.start && m.text_range.end <= slice.end)
        {
            let _ = data.set_data(
                MIME,
                &parsed.value[parsed.offset(slice.start, false)..parsed.offset(slice.end, true)],
            );
        }
        if cut {
            let offset = parsed.text[..slice.start].encode_utf16().count();
            self.commit(parsed.replace(slice, ""));
            self.restore(offset as u32);
            self.close();
        }
    }
    fn restore(self, offset: u32) {
        queue_microtask(move || {
            if let Some(el) = self.single.try_get_untracked().flatten() {
                let _ = el.set_selection_range(offset, offset);
            }
            if let Some(el) = self.multi.try_get_untracked().flatten() {
                let _ = el.set_selection_range(offset, offset);
            }
        });
    }
    fn sync_scroll(self) {
        let (Some(mirror), Some(anchor)) =
            (self.mirror.get_untracked(), self.anchor.get_untracked())
        else {
            return;
        };
        let (x, y) = if let Some(el) = self.single.get_untracked() {
            (el.scroll_left(), 0)
        } else if let Some(el) = self.multi.get_untracked() {
            (0, el.scroll_top())
        } else {
            return;
        };
        mirror.set_scroll_left(x);
        mirror.set_scroll_top(y);
        let mut remaining = self.caret();
        let range = document().create_range().unwrap();
        let mut child = mirror.first_child();
        while let Some(node) = child {
            let len = node
                .text_content()
                .unwrap_or_default()
                .encode_utf16()
                .count() as u32;
            if len > 0 && remaining <= len {
                let text = if node.node_type() == web_sys::Node::TEXT_NODE {
                    node
                } else {
                    node.first_child().unwrap_or(node)
                };
                if range.set_start(&text, remaining).is_ok() {
                    range.collapse_with_to_start(true);
                    let rect = range.get_bounding_client_rect();
                    let bounds = mirror.get_bounding_client_rect();
                    let style = web_sys::HtmlElement::style(&anchor);
                    let _ =
                        style.set_property("left", &format!("{}px", rect.left() - bounds.left()));
                    let _ = style.set_property("top", &format!("{}px", rect.top() - bounds.top()));
                }
                break;
            }
            remaining = remaining.saturating_sub(len);
            child = node.next_sibling();
        }
    }
    fn close(self) {
        self.store.close();
        self.query.set(None);
    }
    fn search(self) {
        if !self.interactive.get_untracked() || self.composing.get_value() {
            return;
        }
        let parsed = self.parsed.get_untracked();
        let caret = byte_offset(&parsed.text, self.caret());
        let query = self.patterns.with_value(|p| {
            detect_query(&parsed, caret, p, |i| {
                self.sources.with_value(|s| s[i].allow_space_in_query)
            })
        });
        if let Some(q) = query {
            if let Some(f) = self.sources.with_value(|v| v[q.source].on_query_change) {
                f.run(q.text.clone());
            }
            self.query.set(Some(q));
            self.store.open();
            queue_microtask(move || {
                if self.store.opened.try_get_untracked() == Some(true) {
                    self.sync_scroll();
                    self.store.select_option(0);
                }
            });
        } else {
            self.close();
        }
    }
    fn commit(self, next: String) {
        self.value.set(next.clone());
        if let Some(f) = self.change {
            f.run(next);
        }
    }
    fn input(self, plain: String) {
        let old = self.parsed.get_untracked();
        if !self.interactive.get_untracked() {
            return;
        }
        let caret = byte_offset(&plain, self.caret());
        let before = self.before.get_value();
        self.before.set_value(None);
        let edit = before.and_then(|prev| {
            let start = prev.start.min(caret);
            let end = prev
                .end
                .max(old.text.len().checked_sub(plain.len() - caret)?);
            (old.text.get(..start) == plain.get(..start)
                && old.text.get(end..) == plain.get(caret..))
            .then_some(start..end)
        });
        let next = if let Some(range) = edit {
            let expanded = old.expand(range.clone());
            let insert = &plain[range.start..caret];
            if range != expanded {
                let position = old.text[..expanded.start].encode_utf16().count()
                    + insert.encode_utf16().count();
                self.restore(position as u32);
            }
            old.replace(expanded, insert)
        } else {
            old.apply_change(&plain)
        };
        self.commit(next);
        self.search();
    }
    fn add(self, item: Choice) {
        let Some(q) = self.query.get_untracked() else {
            return;
        };
        let old = self.parsed.get_untracked();
        let pattern = self.patterns.with_value(|s| s[q.source].clone());
        let (append, add) = self
            .sources
            .with_value(|s| (s[q.source].append_space_on_add, s[q.source].on_add));
        let mut insert = pattern.serialize(&item.value, &item.label);
        if append && !old.text[q.range.end..].starts_with(' ') {
            insert.push(' ');
        }
        let offset = old.text[..q.range.start].encode_utf16().count()
            + item.label.encode_utf16().count()
            + if pattern.with_trigger {
                pattern.trigger.encode_utf16().count()
            } else {
                0
            }
            + usize::from(append);
        self.commit(old.replace(q.range, &insert));
        self.close();
        self.restore(offset as u32);
        if let Some(f) = add {
            f.run(item);
        }
    }
    fn highlight(self) -> AnyView {
        let parsed = self.parsed.get();
        let mut offset = 0;
        let mut views = Vec::new();
        for item in &parsed.mentions {
            let start = item.text_range.start;
            if offset < start {
                views.push(parsed.text[offset..start].to_owned().into_any());
            }
            let text = parsed.text[item.text_range.clone()].to_owned();
            views.push(view!{<span class=css::HIGHLIGHT role="presentation" data-trigger=item.trigger.clone()>{text}</span>}.into_any());
            offset = item.text_range.end;
        }
        if offset < parsed.text.len() {
            views.push(parsed.text[offset..].to_owned().into_any());
        }
        if parsed.text.ends_with('\n') {
            views.push(" ".into_any());
        }
        views.into_any()
    }
}

#[component]
pub fn Mentions(
    #[prop(optional)] mention: Vec<Mention>,
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] single_line: bool,
    #[prop(default = 1)] min_rows: u32,
    #[prop(optional)] max_rows: Option<u32>,
    #[prop(optional)] spellcheck: bool,
    #[prop(default = "interactive")] mode: &'static str,
    #[prop(default = "caret")] anchor_mode: &'static str,
    #[prop(default = "below")] suggestions_placement: &'static str,
    #[prop(default = 250.)] max_dropdown_height: f64,
    #[prop(default="Suggestions".into(),into)] suggestions_label: String,
    #[prop(optional, into)] nothing_found_message: String,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional)] required: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let patterns = StoredValue::new(
        mention
            .iter()
            .map(|m| {
                let mut p = MentionPattern::new(m.trigger.as_deref().unwrap_or("@"));
                if let Some(s) = &m.markup {
                    p.markup = s.clone();
                }
                p.with_trigger = m.with_trigger;
                p
            })
            .collect::<Vec<_>>(),
    );
    let sources = StoredValue::new(mention);
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let store = ComboboxStore::new();
    let parsed =
        Memo::new(move |_| value.with(|v| patterns.with_value(|s| MentionText::parse(v, s))));
    let query = RwSignal::new(None);
    let interactive =
        Signal::derive(move || mode == "interactive" && !disabled.get() && !readonly.get());
    let editor = MentionEditor {
        single: NodeRef::new(),
        multi: NodeRef::new(),
        mirror: NodeRef::new(),
        anchor: NodeRef::new(),
        value,
        patterns,
        parsed,
        sources,
        query,
        store,
        change: on_change,
        composing: StoredValue::new(false),
        interactive,
        before: StoredValue::new(None),
    };
    Effect::new(move |_| {
        if !interactive.get() {
            editor.close();
        }
    });
    let mut field = Field {
        name: "Mentions",
        id: id.unwrap_or_else(|| crate::theme::id("mentions")),
        label,
        description,
        error,
        required,
        disabled,
        size: size.clone(),
        variant,
        radius,
        styles: styles.resolve("Mentions"),
        ..Default::default()
    };
    if single_line {
        set(
            field.styles.styles.entry("wrapper".into()).or_default(),
            "--input-padding-y",
            "0rem",
        );
    }
    let key = move |e: web_sys::KeyboardEvent| {
        if !store.opened.get_untracked() {
            return;
        }
        if e.key() == "Tab" && store.click_selected_option() {
            e.prevent_default();
            return;
        }
        store.handle_key(&e, true);
    };
    let input = move |e: web_sys::Event| {
        let el = event_target::<web_sys::Element>(&e);
        let plain = if let Some(x) = el.dyn_ref::<HtmlInputElement>() {
            x.value()
        } else {
            el.unchecked_ref::<HtmlTextAreaElement>().value()
        };
        editor.input(plain);
    };
    use leptos::attr;
    let field_class = field.styles.classes("field", css::FIELD);
    let attrs = (
        attr::id(field.id.clone()),
        attr::spellcheck(spellcheck.to_string()),
        attr::placeholder(opt(placeholder)),
        attr::required(required),
        attr::readonly(move || readonly.get()),
        attr::disabled(move || disabled.get()),
        attr::aria_describedby(field.described()),
        attr::aria_autocomplete(move || interactive.get().then_some("list")),
        attr::aria_haspopup(move || interactive.get().then_some("listbox")),
        attr::aria_activedescendant(move || store.selected.get()),
        attr::aria_controls(move || store.opened.get().then(|| store.list_id())),
    );
    let events = (
        leptos::ev::on(leptos::ev::keydown, key),
        leptos::ev::on(leptos::ev::input, input),
        leptos::ev::on(leptos::ev::blur, move |_| editor.close()),
        leptos::ev::on(leptos::ev::scroll, move |_| editor.sync_scroll()),
        leptos::ev::on(leptos::ev::beforeinput, move |_| {
            editor.before.set_value(Some(editor.selection()))
        }),
        leptos::ev::on(leptos::ev::copy, move |e| editor.clipboard(e)),
        leptos::ev::on(leptos::ev::paste, move |e| editor.clipboard(e)),
        leptos::ev::on(leptos::ev::cut, move |e| editor.clipboard(e)),
        leptos::ev::on(leptos::ev::compositionstart, move |_| {
            editor.composing.set_value(true)
        }),
        leptos::ev::on(leptos::ev::compositionend, move |_| {
            editor.composing.set_value(false);
            editor.search();
        }),
    );
    let control = if single_line {
        view!{<input node_ref=editor.single class=field_class role="combobox" aria-expanded=move||store.opened.get().to_string()
            prop:value={move||parsed.get().text} {..attrs} {..events}/>}.into_any()
    } else {
        view!{<textarea node_ref=editor.multi class=field_class rows=min_rows prop:value={move||parsed.get().text} {..attrs} {..events}></textarea>}.into_any()
    };
    let mut vars = format!("--mentions-min-rows:{min_rows};");
    if let Some(rows) = max_rows {
        set(&mut vars, "--mentions-max-rows", &rows.to_string());
    }
    let anchor = store.target_id();
    if anchor_mode != "caret" {
        store.set_target_id(format!("{}-wrapper", field.id));
    } else {
        store.set_dropdown_width("240");
    }
    let control = view! {<div class=field.class("input",ic::INPUT) data-variant=field.variant.clone() data-no-overflow="true">
        <div class=css::CONTROL data-single-line=flag(single_line) style=vars>
            <div node_ref=editor.mirror class=field.styles.classes("highlighter",css::HIGHLIGHTER) aria-hidden="true">{move||editor.highlight()}</div>
            {control}
            <div node_ref=editor.anchor id=anchor class=css::CARET_ANCHOR style="top:0;left:0" aria-hidden="true"></div>
        </div>
    </div>};
    let dropdown = dropdown(
        store,
        if suggestions_placement == "above" {
            "top-start"
        } else {
            "bottom-start"
        },
        max_dropdown_height,
        &size,
        &field.styles,
        None,
        move || {
            let nothing = nothing_found_message.clone();
            let items = move || {
                let Some(q) = query.get() else {
                    return ().into_any();
                };
                let (data, render) =
                    sources.with_value(|s| (s[q.source].data, s[q.source].render_suggestion));
                let needle = q.text.to_lowercase();
                let matches = data.with(|items| {
                    items
                        .iter()
                        .filter(|c| {
                            c.label.to_lowercase().contains(&needle)
                                || c.value.to_lowercase().contains(&needle)
                        })
                        .cloned()
                        .collect::<Vec<_>>()
                });
                if matches.is_empty() {
                    return view! {<div class=css::NOTHING_FOUND>{nothing.clone()}</div>}
                        .into_any();
                }
                matches.into_iter().enumerate().map(|(i,item)|{
                let id=crate::theme::id("mention-option");
                let active=id.clone();
                let selected=Signal::derive(move||store.selected.with(|s|s.as_ref()==Some(&active)));
                let disabled=item.disabled;
                let content=render.map_or_else(||item.label.clone().into_any(),|f|f.run(item.clone()));
                view!{<div id=id class=cb::OPTION role="option" data-combobox-option="" data-combobox-disabled=flag(disabled)
                    data-combobox-selected=move||flag(selected.get()) aria-selected=move||selected.get().to_string()
                    on:pointerenter=move|_|store.select_option(i) on:click=move|_|if !disabled{editor.add(item.clone());}>{content}</div>}
            }).collect_view().into_any()
            };
            view!{<div id=store.list_id() role="listbox" aria-label=suggestions_label.clone() class=cb::OPTIONS>{items}</div>}.into_any()
        },
    );
    let control = field.wrap(control.into_any(), None, None, true, false);
    view! {{control}{dropdown}{opt(name).map(|name|view!{<input type="hidden" name=name value=move||value.get()/>})}}
}
