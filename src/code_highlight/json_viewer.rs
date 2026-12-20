use super::{clipboard_handler, copy_icon};
use crate::{
    ScrollArea,
    classes::{json_viewer as css, unstyled_button},
    dom,
    theme::*,
};
use leptos::prelude::*;
use serde_json::Value;
use std::{collections::BTreeMap, ops::Range};
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

fn value_copy_icon(copied: RwSignal<bool>) -> impl IntoView {
    const CHECK: &str = "M13.78 4.22a.75.75 0 0 1 0 1.06l-7.25 7.25a.75.75 0 0 1-1.06 0L2.22 9.28a.751.751 0 0 1 .018-1.042.751.751 0 0 1 1.042-.018L6 10.94l6.72-6.72a.75.75 0 0 1 1.06 0Z";
    const BACK: &str = "M0 6.75C0 5.784.784 5 1.75 5h1.5a.75.75 0 0 1 0 1.5h-1.5a.25.25 0 0 0-.25.25v7.5c0 .138.112.25.25.25h7.5a.25.25 0 0 0 .25-.25v-1.5a.75.75 0 0 1 1.5 0v1.5A1.75 1.75 0 0 1 9.25 16h-7.5A1.75 1.75 0 0 1 0 14.25Z";
    const FRONT: &str = "M5 1.75C5 .784 5.784 0 6.75 0h7.5C15.216 0 16 .784 16 1.75v7.5A1.75 1.75 0 0 1 14.25 11h-7.5A1.75 1.75 0 0 1 5 9.25Zm1.75-.25a.25.25 0 0 0-.25.25v7.5c0 .138.112.25.25.25h7.5a.25.25 0 0 0 .25-.25v-7.5a.25.25 0 0 0-.25-.25Z";
    view! {<svg viewBox="0 0 16 16" width="14" height="14" fill="currentColor" aria-hidden="true">
        <path d=move||if copied.get(){CHECK}else{BACK}/>
        {move||(!copied.get()).then(||view!{<path d=FRONT/>})}
    </svg>}
}

pub fn serialize_json_viewer_path(segments: &[impl AsRef<str>]) -> String {
    segments
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<_>>()
        .join("\0")
}
fn chunk_name(range: &Range<usize>) -> String {
    format!("[{}...{}]", range.start, range.end - 1)
}
fn chunks(len: usize, group: usize) -> Option<impl Iterator<Item = Range<usize>>> {
    (group > 0 && len > group).then(|| {
        (0..len)
            .step_by(group)
            .map(move |i| i..(i + group).min(len))
    })
}
fn expandable_paths(value: &Value, depth: usize, group: usize) -> Vec<String> {
    fn visit(
        value: &Value,
        path: &mut Vec<String>,
        depth: usize,
        group: usize,
        out: &mut Vec<String>,
    ) {
        if depth == 0 {
            return;
        }
        if !matches!(value,Value::Object(v) if !v.is_empty())
            && !matches!(value,Value::Array(v) if !v.is_empty())
        {
            return;
        }
        if !path.is_empty() {
            out.push(serialize_json_viewer_path(path));
        }
        if depth == 1 {
            return;
        }
        if let Value::Object(v) = value {
            for (k, x) in v {
                path.push(k.clone());
                visit(x, path, depth - 1, group, out);
                path.pop();
            }
        } else if let Value::Array(v) = value {
            if let Some(ranges) = chunks(v.len(), group) {
                for range in ranges {
                    path.push(chunk_name(&range));
                    out.push(serialize_json_viewer_path(path));
                    path.pop();
                    for i in range {
                        path.push(i.to_string());
                        visit(&v[i], path, depth - 2, group, out);
                        path.pop();
                    }
                }
            } else {
                for (i, x) in v.iter().enumerate() {
                    path.push(i.to_string());
                    visit(x, path, depth - 1, group, out);
                    path.pop();
                }
            }
        }
    }
    let mut out = Vec::new();
    visit(value, &mut Vec::new(), depth, group, &mut out);
    out
}
fn string_content(value: &str, quoted: bool, limit: Option<usize>) -> String {
    let mut len = 0;
    let mut end = value.len();
    if let Some(max) = limit {
        for (i, c) in value.char_indices() {
            len += c.len_utf16();
            if len > max {
                end = i;
                break;
            }
        }
    }
    let mut s = value[..end].to_owned();
    if end < value.len() {
        s.push_str("...");
    }
    if quoted {
        Value::String(s).to_string()
    } else {
        s
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct JsonSelection {
    pub path: Vec<String>,
    pub value: Value,
}

#[derive(Clone, Copy)]
struct Viewer {
    styles: StoredValue<Styles>,
    paths: RwSignal<Vec<String>>,
    all: bool,
    chevrons: bool,
    types: bool,
    size: bool,
    copy: bool,
    quoted: bool,
    key_quotes: bool,
    sorted: bool,
    group: usize,
    max: usize,
    limit: Option<usize>,
    compare: Option<fn(&str, &str) -> std::cmp::Ordering>,
    copy_label: StoredValue<String>,
    copied_label: StoredValue<String>,
    highlights: StoredValue<BTreeMap<String, String>>,
    on_change: Option<Callback<Vec<String>>>,
    on_select: Option<Callback<JsonSelection>>,
}
#[derive(Clone)]
struct Node {
    source: StoredValue<Value>,
    path: Vec<String>,
    name: Option<String>,
    level: usize,
    chunk: Option<Range<usize>>,
}
impl Node {
    fn read<T>(&self, f: impl FnOnce(&Value) -> T) -> T {
        self.source.with_value(|root| {
            let mut v = root;
            for key in &self.path {
                v = if v.is_array() {
                    &v[key.parse::<usize>().unwrap()]
                } else {
                    &v[key]
                };
            }
            f(v)
        })
    }
    fn child(&self, key: String, named: bool) -> Self {
        let mut path = self.path.clone();
        path.push(key.clone());
        Self {
            source: self.source,
            path,
            name: named.then_some(key),
            level: self.level + 1,
            chunk: None,
        }
    }
    fn key(&self) -> String {
        let mut path = self.path.clone();
        if let Some(c) = self.chunk.as_ref() {
            path.push(chunk_name(c));
        }
        serialize_json_viewer_path(&path)
    }
}
fn keyboard(e: KeyboardEvent, open: Option<bool>, action: Option<Callback<()>>) {
    if e.is_composing() || e.default_prevented() {
        return;
    }
    let Some(row) = e
        .current_target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    else {
        return;
    };
    if (e.ctrl_key() || e.meta_key())
        && !e.shift_key()
        && !e.alt_key()
        && e.key().eq_ignore_ascii_case("c")
    {
        if !window()
            .get_selection()
            .ok()
            .flatten()
            .is_some_and(|s| !s.is_collapsed())
        {
            if let Ok(Some(el)) = row.query_selector("[data-jv-copy]") {
                e.prevent_default();
                e.stop_propagation();
                el.unchecked_into::<web_sys::HtmlElement>().click();
            }
        }
        return;
    }
    let Some(wrapper) = row.parent_element() else {
        return;
    };
    match e.key().as_str() {
        "ArrowDown" | "ArrowUp" | "Home" | "End" => dom::navigate_from(
            &e,
            &row,
            "[data-jv-root]",
            "[data-jv-node]",
            true,
            false,
            false,
        ),
        "ArrowRight" if open == Some(true) => {
            if let Ok(Some(child)) = wrapper.query_selector(":scope > [role=group] [data-jv-node]")
            {
                dom::focus(&child);
            }
        }
        "ArrowLeft" if open != Some(true) || action.is_none() => {
            if let Some(parent) = wrapper.parent_element().and_then(|p| p.parent_element())
                && let Ok(Some(el)) = parent.query_selector(":scope > [data-jv-node]")
            {
                dom::focus(&el);
            }
        }
        "Enter" | " " if e.target() == e.current_target() => {
            if let Some(f) = action {
                f.run(());
            }
        }
        "ArrowRight" | "ArrowLeft" if open.is_some() => {
            if let Some(f) = action {
                f.run(());
            }
        }
        _ => return,
    }
    e.prevent_default();
    e.stop_propagation();
}
impl Viewer {
    fn class(self, key: &str, base: &str) -> String {
        self.styles.with_value(|s| s.classes(key, base))
    }
    fn button(self, key: &str, base: &str) -> String {
        self.class(
            key,
            &join(&["mantine-focus-auto", base, unstyled_button::ROOT]),
        )
    }
    fn update(self, paths: Vec<String>) {
        self.paths.set(paths);
        if let Some(f) = self.on_change {
            f.run(self.paths.get_untracked());
        }
    }
    fn copy_button(self, value: Signal<String>, all: bool) -> AnyView {
        let copied = RwSignal::new(false);
        let click = clipboard_handler(value, 1000, copied, None);
        let class = if all {
            self.button("copyAllButton", css::COPY_ALL_BUTTON)
        } else {
            self.button("copyButton", css::COPY_BUTTON)
        };
        let label = move || {
            if copied.get() {
                self.copied_label.get_value()
            } else if all {
                format!("{} JSON", self.copy_label.get_value())
            } else {
                self.copy_label.get_value()
            }
        };
        view!{<button type="button" class=class data-jv-copy=flag(!all) aria-label=label title=label tabindex=(!all).then_some(-1)
            on:click=move|e|{e.stop_propagation();click.run(e);}
            on:keydown=move|e|if matches!(e.key().as_str(),"Enter"|" "){e.stop_propagation();}>
            {if all{copy_icon(copied,Some(16)).into_any()}else{value_copy_icon(copied).into_any()}}
        </button>}.into_any()
    }
    fn branch(
        self,
        node: Node,
        len: usize,
        array: bool,
        open: Memo<bool>,
        bracket: &'static str,
    ) -> AnyView {
        let group = node.chunk.is_none() && array && self.group != 0 && len > self.group;
        let count = if node.chunk.is_some() || group {
            len
        } else {
            len.min(self.max)
        };
        (move||open.get().then(||{
            let children=if group{
                chunks(len,self.group).unwrap().map(|range|self.row(Node{chunk:Some(range),level:node.level+1,name:None,..node.clone()})).collect::<Vec<_>>()
            }else if array{
                node.chunk.clone().unwrap_or(0..count).map(|i|self.row(node.child(i.to_string(),false))).collect()
            }else{
                let mut keys=node.read(|v|v.as_object().unwrap().keys().cloned().collect::<Vec<_>>());
                if let Some(cmp)=self.compare{keys.sort_by(|a,b|cmp(a,b));}
                else if self.sorted{keys.sort();}
                keys.into_iter().take(count).map(|k|self.row(node.child(k,true))).collect()
            };
            view!{<div role="group" style="padding-left:var(--jv-indent)">{children}
                {(len>count).then(||view!{<div class=self.class("row",css::ROW) data-jv-row="true">
                    <span class=self.class("size",css::SIZE)>{format!("... {} more {}",len-count,if array{"items"}else{"keys"})}</span>
                </div>})}
            </div><div class=self.class("row",css::ROW) data-jv-row="true" aria-hidden="true">
                <span class=self.class("bracket",css::BRACKET)>{bracket}</span>
            </div>}
        })).into_any()
    }
    fn row(self, node: Node) -> AnyView {
        let (kind, label, count) = node.read(|v| match v {
            Value::Array(x) => ("array", "array", Some(x.len())),
            Value::Object(x) => ("object", "object", Some(x.len())),
            Value::String(_) => ("string", "string", None),
            Value::Null => ("null", "null", None),
            Value::Bool(_) => ("boolean", "bool", None),
            Value::Number(n) => (
                "number",
                if n.as_f64().is_some_and(|v| v.fract() == 0.) {
                    "int"
                } else {
                    "float"
                },
                None,
            ),
        });
        let group = node.chunk.is_some();
        let count = node.chunk.as_ref().map(Range::len).or(count);
        let root = node.level == 1;
        let key = node.key();
        let highlight = self.highlights.with_value(|h| h.get(&key).cloned());
        let expandable = count.is_some_and(|v| v > 0);
        let toggle = expandable && !root && !self.all;
        let key = StoredValue::new(key);
        let open = Memo::new(move |_| {
            expandable
                && (root
                    || self.all
                    || self
                        .paths
                        .with(|paths| key.with_value(|k| paths.contains(k))))
        });
        let action = if toggle {
            Some(Callback::new(move |_| {
                let k = key.get_value();
                let mut paths = self.paths.get_untracked();
                if let Some(i) = paths.iter().position(|p| *p == k) {
                    paths.remove(i);
                } else {
                    paths.push(k);
                }
                self.update(paths);
            }))
        } else if count.is_none() {
            let n = node.clone();
            self.on_select.map(|select| {
                Callback::new(move |_| {
                    select.run(JsonSelection {
                        path: n.path.clone(),
                        value: n.read(Clone::clone),
                    })
                })
            })
        } else {
            None
        };
        let title = node.chunk.as_ref().map(chunk_name).or_else(|| {
            node.name.as_ref().map(|name| {
                let key = if self.key_quotes {
                    Value::String(name.clone()).to_string()
                } else {
                    name.clone()
                };
                format!("{key}: ")
            })
        });
        let arrow=(toggle&&self.chevrons).then(||view!{
            <span class=self.class("toggle",css::TOGGLE) data-expanded=move||flag(open.get())>
                <svg viewBox="0 0 16 16" width="12" height="12" fill="currentColor" aria-hidden="true"><path d="M6.22 3.22a.75.75 0 0 1 1.06 0l4.25 4.25a.75.75 0 0 1 0 1.06l-4.25 4.25a.75.75 0 1 1-1.06-1.06L9.94 8 6.22 4.28a.75.75 0 0 1 0-1.06Z"/></svg>
            </span>
        });
        let array = kind == "array";
        let (left, right) = if array { ("[", "]") } else { ("{", "}") };
        let content = if let Some(len) = count {
            view!{<span class=self.class("bracket",css::BRACKET)>{if len==0{format!("{left}{right}")}else{left.into()}}</span>
                {move||(expandable&&!open.get()).then(||view!{<span class=self.class("ellipsis",css::ELLIPSIS)>"..."</span>
                    <span class=self.class("bracket",css::BRACKET)>{right}</span>})}
            }.into_any()
        } else {
            let n = node.clone();
            let limit = self.limit.filter(|limit| {
                n.read(|v| {
                    v.as_str()
                        .is_some_and(|s| s.encode_utf16().count() > *limit)
                })
            });
            let full = RwSignal::new(false);
            let text = Memo::new(move |_| {
                n.read(|v| match v {
                    Value::String(s) => {
                        string_content(s, self.quoted, if full.get() { None } else { limit })
                    }
                    _ => v.to_string(),
                })
            });
            view!{
                <span class=self.class("value",css::VALUE) data-value-type=kind
                    data-wrap=move||flag(kind=="string"&&text.with(|s|s.encode_utf16().count()>20))>{move||text.get()}</span>
                {limit.map(|_|view!{<button type="button" class=self.button("ellipsis",css::ELLIPSIS)
                    on:click=move|e|{e.stop_propagation();full.update(|v|*v=!*v);}
                    aria-expanded=move||full.get().to_string() data-clickable="true">
                    {move||if full.get(){"show less"}else{"show more"}}
                </button>})}
            }.into_any()
        };
        let copy = (self.copy && !group).then(|| {
            let n = node.clone();
            self.copy_button(
                Signal::derive(move || n.read(|v| serde_json::to_string_pretty(v).unwrap())),
                false,
            )
        });
        let level = node.level;
        let children = count
            .filter(|n| *n != 0)
            .map(|n| self.branch(node, n, array, open, right));
        view!{
            <div class=self.class("node",css::NODE) data-type=kind data-jv-node-wrapper="true" data-highlight=highlight>
                {view!{<div class=self.class("row",css::ROW) role="treeitem"
                    aria-expanded=move||expandable.then(||open.get().to_string()) aria-selected=(action.is_some()&&count.is_none()).then_some("false")
                    data-hoverable="true" data-jv-node="true" data-jv-row="true" data-root=flag(root) tabindex=if root{0}else{-1}
                    on:click=move|e|if let Some(f)=action{e.stop_propagation();f.run(());}
                    on:keydown=move|e|keyboard(e,expandable.then(||open.get_untracked()),action)>
                    {arrow}{title.map(|t|view!{<span class=self.class("key",css::KEY) data-key="true">{t}</span>})}{content}
                    {(self.types&&!group).then(||view!{<span class=self.class("type",css::TYPE) data-value-type=kind>{label}</span>})}
                    {count.filter(|_|self.size).map(|n|view!{<span class=self.class("size",css::SIZE)>{format!("{n} {}",if array{"items"}else{"keys"})}</span>})}
                    {copy}
                </div>}.attr("aria-level",level)}{children}
            </div>
        }.into_any()
    }
}

#[component]
pub fn JsonViewer(
    #[prop(into)] value: Signal<Value>,
    #[prop(optional, into)] root_name: String,
    #[prop(default = 1)] default_expand_depth: usize,
    #[prop(optional)] expanded_paths: Option<RwSignal<Vec<String>>>,
    #[prop(optional)] on_expanded_paths_change: Option<Callback<Vec<String>>>,
    #[prop(default = 100)] max_display_length: usize,
    #[prop(optional)] with_types: bool,
    #[prop(optional)] with_size: bool,
    #[prop(optional)] with_copy: bool,
    #[prop(optional)] with_copy_button: bool,
    #[prop(default = true)] with_quotes: bool,
    #[prop(optional)] with_key_quotes: bool,
    #[prop(optional)] collapse_strings_after_length: Option<usize>,
    #[prop(optional)] sort_keys: bool,
    #[prop(optional)] compare_keys: Option<fn(&str, &str) -> std::cmp::Ordering>,
    #[prop(optional)] group_arrays_after_length: usize,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] font_size: String,
    #[prop(default = 16.)] indent_width: f64,
    #[prop(optional)] with_border: bool,
    #[prop(default="Copy".into(),into)] copy_label: String,
    #[prop(default="Copied".into(),into)] copied_label: String,
    #[prop(optional)] on_value_select: Option<Callback<JsonSelection>>,
    #[prop(default="Expand all".into(),into)] expand_all_label: String,
    #[prop(default="Collapse all".into(),into)] collapse_all_label: String,
    #[prop(optional)] with_controls: bool,
    #[prop(optional)] highlight_items: BTreeMap<String, String>,
    #[prop(optional)] all_expanded: bool,
    #[prop(optional)] with_line_numbers: bool,
    #[prop(optional)] with_chevrons: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let mut vars = String::new();
    set(&mut vars, "--jv-radius", &crate::radius(&radius));
    set(&mut vars, "--jv-fz", &crate::font_size(&font_size));
    set(&mut vars, "--jv-indent", &rem(indent_width));
    let initial = move |depth| {
        value.with_untracked(|v| expandable_paths(v, depth, group_arrays_after_length))
    };
    let paths = expanded_paths.unwrap_or_else(|| RwSignal::new(initial(default_expand_depth)));
    let ctx = Viewer {
        styles: StoredValue::new(styles.resolve("JsonViewer")),
        paths,
        all: all_expanded,
        chevrons: with_chevrons,
        types: with_types,
        size: with_size,
        copy: with_copy,
        quoted: with_quotes,
        key_quotes: with_key_quotes,
        sorted: sort_keys,
        group: group_arrays_after_length,
        max: max_display_length,
        limit: collapse_strings_after_length,
        compare: compare_keys,
        copy_label: StoredValue::new(copy_label),
        copied_label: StoredValue::new(copied_label),
        highlights: StoredValue::new(highlight_items),
        on_change: on_expanded_paths_change,
        on_select: on_value_select,
    };
    let content = NodeRef::<leptos::html::Div>::new();
    let lines=with_line_numbers.then(||{
        let heights=RwSignal::new(Vec::<f64>::new());
        Effect::new(move|_|{
            let Some(tree)=content.get()else{return;};
            paths.track();value.track();
            let el=tree.clone();
            let measure=move||{
                let nodes=el.query_selector_all("[data-jv-row]").unwrap();
                let next=(0..nodes.length()).filter_map(|i|nodes.item(i)?.dyn_into::<web_sys::Element>().ok()).map(|n|n.get_bounding_client_rect().height()).collect::<Vec<_>>();
                if !heights.with_untracked(|v|v==&next){heights.set(next);}
            };
            measure();dom::observe(&[&tree],measure);
        });
        view!{<div class=ctx.class("lineNumbers",css::LINE_NUMBERS) aria-hidden="true">{move||heights.get().into_iter().enumerate().map(|(i,h)|view!{<div style:height=format!("{h}px")>{i+1}</div>}).collect_view()}</div>}
    });
    let name = opt(root_name);
    let label = name.clone().unwrap_or_else(|| "JSON".into());
    let scroll = Styles::default().class(
        "root",
        ctx.class("scrollarea", "mantine-JsonViewer-scrollarea"),
    );
    view! {
        <div class=ctx.class("root",css::ROOT) data-jv-root="true" data-with-border=flag(with_border) style=ctx.styles.with_value(|s|s.css("root",&vars))>
            {with_copy_button.then(||ctx.copy_button(Signal::derive(move||value.with(|v|serde_json::to_string_pretty(v).unwrap())),true))}
            {(with_controls&&!all_expanded).then(||view!{
                <div class=ctx.class("controls",css::CONTROLS)>
                    <button type="button" class=ctx.button("control",css::CONTROL) on:click=move|_|ctx.update(initial(usize::MAX))>{expand_all_label}</button>
                    <button type="button" class=ctx.button("control",css::CONTROL) on:click=move|_|ctx.update(Vec::new())>{collapse_all_label}</button>
                </div>
            })}
            <ScrollArea scrollbar_size="4" styles=scroll>
                <div class=ctx.class("wrapper",css::WRAPPER)>{lines}
                    <div class=ctx.class("content",css::CONTENT) role="tree" aria-label=label node_ref=content>
                        {move||ctx.row(Node{source:StoredValue::new(value.get()),path:Vec::new(),name:name.clone(),level:1,chunk:None})}
                    </div>
                </div>
            </ScrollArea>
        </div>
    }
}
