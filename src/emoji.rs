use crate::{
    Input, InputClearButton, InputPlaceholder, Popover, PopoverDropdown, PopoverTarget, ScrollArea,
    ScrollPosition,
    classes::{self as c, emoji_picker as css, emoji_picker_input as field_css},
    floating::{FLOAT_CSS, Floating},
    input::Field,
    theme::*,
};
use leptos::prelude::*;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
};
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

pub const EMOJI_CATEGORIES: [(&str, &str, &str); 9] = [
    ("frequent", "Frequently Used", "🕐"),
    ("people", "Smileys & People", "😀"),
    ("nature", "Animals & Nature", "🐻"),
    ("foods", "Food & Drink", "🍔"),
    ("activity", "Activity", "⚽"),
    ("places", "Travel & Places", "🚗"),
    ("objects", "Objects", "💡"),
    ("symbols", "Symbols", "♻️"),
    ("flags", "Flags", "🏳️"),
];
const TONES: [&str; 6] = ["👋", "👋🏻", "👋🏼", "👋🏽", "👋🏾", "👋🏿"];
const TONE_NAMES: [&str; 6] = [
    "Default skin tone",
    "Light skin tone",
    "Medium-light skin tone",
    "Medium skin tone",
    "Medium-dark skin tone",
    "Dark skin tone",
];
fn category(id: &str) -> (&str, &str) {
    EMOJI_CATEGORIES
        .iter()
        .find(|c| c.0 == id)
        .map(|c| (c.1, c.2))
        .unwrap_or((id, ""))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Emoji {
    pub id: String,
    pub name: String,
    pub emoji: String,
    pub keywords: Vec<String>,
    pub skins: Vec<String>,
    pub version: Option<f64>,
}
impl Emoji {
    pub fn new(id: impl Into<String>, name: impl Into<String>, emoji: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            emoji: emoji.into(),
            ..Self::default()
        }
    }
    pub fn toned(&self, tone: usize) -> Self {
        let mut next = self.clone();
        if let Some(variant) = tone.checked_sub(1).and_then(|i| self.skins.get(i)) {
            next.emoji = variant.clone();
        }
        next
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmojiCategory {
    pub id: String,
    pub label: String,
    pub emojis: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmojiData {
    pub categories: Vec<EmojiCategory>,
    pub emojis: BTreeMap<String, Emoji>,
}
impl EmojiData {
    pub fn group(mut self, id: &str, label: &str, emojis: Vec<Emoji>) -> Self {
        let keys = emojis.iter().map(|v| v.id.clone()).collect();
        for item in emojis {
            self.emojis.insert(item.id.clone(), item);
        }
        self.categories.push(EmojiCategory {
            id: id.into(),
            label: label.into(),
            emojis: keys,
        });
        self
    }
}
fn strings(data: &Value) -> Vec<String> {
    data.as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}
pub fn emoji_mart_adapter(data: &Value) -> EmojiData {
    let mut result = EmojiData::default();
    for (id, value) in data["emojis"].as_object().into_iter().flatten() {
        let Some(name) = value["name"].as_str() else {
            continue;
        };
        let mut skins = value["skins"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v["native"].as_str().map(str::to_owned));
        let Some(emoji) = skins.next() else { continue };
        let mut skins = skins.collect::<Vec<_>>();
        if skins.len() != 5 {
            skins.clear();
        }
        result.emojis.insert(
            id.clone(),
            Emoji {
                id: id.clone(),
                name: name.into(),
                emoji,
                skins,
                keywords: strings(&value["keywords"]),
                version: value["version"].as_f64(),
            },
        );
    }
    for group in data["categories"].as_array().into_iter().flatten() {
        let Some(id) = group["id"].as_str() else {
            continue;
        };
        result.categories.push(EmojiCategory {
            id: id.to_owned(),
            label: category(id).0.to_owned(),
            emojis: strings(&group["emojis"]),
        });
    }
    result
}
pub fn emojibase_adapter(data: &Value) -> EmojiData {
    let mut grouped = BTreeMap::<&str, Vec<(u64, Emoji)>>::new();
    for item in data.as_array().into_iter().flatten() {
        let cat = match item["group"].as_u64() {
            Some(0 | 1) => "people",
            Some(3) => "nature",
            Some(4) => "foods",
            Some(5) => "places",
            Some(6) => "activity",
            Some(7) => "objects",
            Some(8) => "symbols",
            Some(9) => "flags",
            _ => continue,
        };
        let (Some(id), Some(label), Some(glyph)) = (
            item["hexcode"].as_str(),
            item["label"].as_str(),
            item["emoji"].as_str(),
        ) else {
            continue;
        };
        let mut emoji = Emoji::new(id, label, glyph);
        emoji.keywords = strings(&item["tags"]);
        emoji.version = item["version"].as_f64();
        let mut skins = BTreeMap::new();
        for variant in item["skins"].as_array().into_iter().flatten() {
            let value = &variant["tone"];
            let tone = value.as_u64().or_else(|| {
                let values = value.as_array()?;
                let first = values.first()?;
                values
                    .iter()
                    .all(|v| v == first)
                    .then(|| first.as_u64())
                    .flatten()
            });
            if let (Some(tone @ 1..=5), Some(glyph)) = (tone, variant["emoji"].as_str()) {
                skins.entry(tone).or_insert(glyph.to_owned());
            }
        }
        if skins.len() == 5 {
            emoji.skins = skins.into_values().collect();
        }
        grouped
            .entry(cat)
            .or_default()
            .push((item["order"].as_u64().unwrap_or(u64::MAX), emoji));
    }
    let mut out = EmojiData::default();
    for (id, label, _) in EMOJI_CATEGORIES {
        if let Some(mut entries) = grouped.remove(id) {
            entries.sort_by_key(|v| v.0);
            out = out.group(
                id,
                label,
                entries.into_iter().map(|(_, emoji)| emoji).collect(),
            );
        }
    }
    out
}
pub fn search_emojis<'a>(data: &'a EmojiData, query: &str) -> Vec<&'a Emoji> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return vec![];
    }
    let mut seen = HashSet::new();
    data.categories
        .iter()
        .flat_map(|g| g.emojis.iter())
        .filter_map(|key| data.emojis.get(key))
        .filter(|e| {
            seen.insert(&e.id)
                && (e.id == q
                    || e.name.to_lowercase().contains(&q)
                    || e.keywords.iter().any(|s| s.to_lowercase().starts_with(&q)))
        })
        .collect()
}

#[derive(Clone, PartialEq)]
struct Row {
    start: usize,
    len: usize,
    top: i32,
    height: i32,
    header: Option<(String, String)>,
}
#[derive(Clone, PartialEq, Default)]
struct GridModel {
    rows: Vec<Row>,
    keys: Vec<String>,
    lines: Vec<usize>,
    height: i32,
}
impl GridModel {
    fn new(data: &EmojiData, query: &str, columns: usize, cell: i32) -> Self {
        let mut model = Self::default();
        let mut add = |label: Option<(String, String)>, values: Vec<String>| {
            if values.is_empty() {
                return;
            }
            if label.is_some() {
                model.rows.push(Row {
                    start: model.keys.len(),
                    len: 0,
                    top: model.height,
                    height: 32,
                    header: label,
                });
                model.height += 32;
            }
            for chunk in values.chunks(columns) {
                model.lines.push(model.rows.len());
                model.rows.push(Row {
                    start: model.keys.len(),
                    len: chunk.len(),
                    top: model.height,
                    height: cell,
                    header: None,
                });
                model.keys.extend_from_slice(chunk);
                model.height += cell;
            }
        };
        if query.trim().is_empty() {
            for group in &data.categories {
                add(
                    Some((group.id.clone(), group.label.clone())),
                    group
                        .emojis
                        .iter()
                        .filter(|id| data.emojis.contains_key(*id))
                        .cloned()
                        .collect(),
                );
            }
        } else {
            add(
                None,
                search_emojis(data, query)
                    .into_iter()
                    .map(|e| e.id.clone())
                    .collect(),
            );
        }
        model
    }
    fn row(&self, index: usize) -> Option<usize> {
        self.lines.iter().position(|i| {
            let r = &self.rows[*i];
            r.start <= index && r.start + r.len > index
        })
    }
    fn step(&self, index: usize, key: &str, rtl: bool) -> usize {
        let n = self.keys.len();
        if n == 0 {
            return 0;
        }
        let current = index.min(n - 1);
        match key {
            "Home" => 0,
            "End" => n - 1,
            "ArrowLeft" | "ArrowRight" => {
                if (key == "ArrowRight") != rtl {
                    (current + 1).min(n - 1)
                } else {
                    current.saturating_sub(1)
                }
            }
            "ArrowUp" | "ArrowDown" => {
                let Some(line) = self.row(current) else {
                    return current;
                };
                let Some(target) = line
                    .checked_add_signed(if key == "ArrowUp" { -1 } else { 1 })
                    .and_then(|i| self.lines.get(i))
                else {
                    return current;
                };
                let row = &self.rows[*target];
                row.start + (current - self.rows[self.lines[line]].start).min(row.len - 1)
            }
            _ => current,
        }
    }
}

#[derive(Clone, Copy)]
struct Picker {
    data: StoredValue<Arc<EmojiData>>,
    model: Memo<GridModel>,
    active: RwSignal<usize>,
    keys: RwSignal<bool>,
    tone: RwSignal<usize>,
    viewport: NodeRef<leptos::html::Div>,
    search: NodeRef<leptos::html::Input>,
    prefix: StoredValue<String>,
    styles: StoredValue<Styles>,
    select: Option<Callback<Emoji>>,
    query: RwSignal<String>,
    change: Option<Callback<String>>,
}
impl Picker {
    fn emoji(self, index: usize, tone: usize) -> Option<Emoji> {
        self.model.with(|model| {
            self.data.with_value(|data| {
                data.emojis
                    .get(model.keys.get(index)?)
                    .map(|v| v.toned(tone))
            })
        })
    }
    fn name(self, index: usize) -> String {
        format!("{}-{index}", self.prefix.get_value())
    }
    fn choose(self, i: usize) {
        if let Some(cb) = self.select
            && let Some(emoji) = untrack(|| self.emoji(i, self.tone.get_untracked()))
        {
            cb.run(emoji);
        }
    }
    fn update(self, q: String) {
        self.query.set(q.clone());
        if let Some(cb) = self.change {
            cb.run(q);
        }
    }
    fn jump(self, top: i32, bottom: i32, exact: bool) {
        if let Some(view) = self.viewport.get_untracked() {
            if exact || top < view.scroll_top() {
                view.set_scroll_top(top);
            } else if bottom > view.scroll_top() + view.client_height() {
                view.set_scroll_top(bottom - view.client_height());
            }
        }
    }
    fn navigate(self, e: KeyboardEvent, search: bool) {
        if e.is_composing() || e.alt_key() || e.ctrl_key() || e.meta_key() {
            return;
        }
        let key = e.key();
        if key == "Escape"
            && !search
            && let Some(field) = self.search.get_untracked()
        {
            e.prevent_default();
            e.stop_propagation();
            let _ = field.focus();
            return;
        }
        if search && !matches!(key.as_str(), "ArrowDown" | "ArrowUp" | "Enter") {
            return;
        }
        if self.model.with_untracked(|m| m.keys.is_empty()) {
            return;
        }
        let active = self.active.get_untracked();
        match key.as_str() {
            "Enter" | " " => self.choose(active),
            "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End" => {
                let rtl = self
                    .viewport
                    .get_untracked()
                    .is_some_and(|v| crate::dom::rtl(&v));
                self.model.with_untracked(|model| {
                    let index = model.step(active, &key, rtl);
                    self.keys.set(true);
                    self.active.set(index);
                    if let Some(i) = model.row(index) {
                        let row = &model.rows[model.lines[i]];
                        self.jump(row.top, row.top + row.height, false);
                    }
                });
            }
            _ => return,
        }
        e.prevent_default();
        e.stop_propagation();
    }
    fn row(self, row: &Row, columns: usize) -> AnyView {
        let style = format!(
            "position:absolute;top:0;left:0;width:100%;height:{}px;transform:translateY({}px)",
            row.height, row.top
        );
        let styles = self.styles.get_value();
        if let Some((id, label)) = &row.header {
            return view!{<div role="row" class=styles.classes("categoryLabel",css::CATEGORY_LABEL) style=styles.css("categoryLabel",&style) data-category=id.clone()>
                <span role="columnheader" aria-colspan=columns>{label.clone()}</span>
            </div>}.into_any();
        }
        let class = styles.classes(
            "emoji",
            &join(&["mantine-focus-auto", css::EMOJI, c::unstyled_button::ROOT]),
        );
        let cells=(row.start..row.start+row.len).map(|i|{
            let e=self.emoji(i,0).unwrap();
            let name=e.name.clone();
            view!{<button type="button" tabindex="-1" role="gridcell" id=self.name(i) class=class.clone() style=styles.css("emoji","")
                aria-label=name.clone() title=name data-emoji-index=i data-focused=move||flag(self.keys.get()&&self.active.get()==i)
                on:pointermove=move|_|{self.keys.set(false);self.active.set(i);}
                on:mousedown=move|e|e.prevent_default() on:click=move|_|{self.active.set(i);self.choose(i);}>
                {move||e.toned(self.tone.get()).emoji}
            </button>}
        }).collect_view();
        view!{<div role="row" class=styles.classes("grid",css::GRID) style=styles.css("grid",&style)>{cells}</div>}.into_any()
    }
}

fn skin_tone_button(
    tone: RwSignal<usize>,
    change: Option<Callback<usize>>,
    styles: &Styles,
) -> AnyView {
    let opened = RwSignal::new(false);
    let anchor = id("tone");
    let key = StoredValue::new(anchor.clone());
    let node = NodeRef::new();
    let mut popup = Floating::at(anchor.clone(), "top");
    popup.width = String::new();
    popup.trap_focus = true;
    popup.return_focus = true;
    popup.arrow = 7.;
    popup.attach(
        node,
        opened.into(),
        Callback::new(move |_| opened.set(false)),
    );
    let button = styles.classes(
        "skinToneButton",
        &join(&[
            "mantine-focus-auto",
            css::SKIN_TONE_BUTTON,
            c::unstyled_button::ROOT,
        ]),
    );
    let selector = styles.classes("skinToneSelector", css::SKIN_TONE_SELECTOR);
    let dropdown = styles.classes(
        "skinToneDropdown",
        &join(&[c::popover::DROPDOWN, css::SKIN_TONE_DROPDOWN]),
    );
    view!{<button type="button" id=anchor aria-label="Skin tone" title="Skin tone" aria-haspopup="dialog" class=button.clone()
        aria-expanded=move||opened.get().to_string() on:click=move|_|opened.update(|v|*v=!*v)>{move||TONES[tone.get().min(5)]}</button>
        {move||opened.get().then(||view!{
            <div popover="manual" node_ref=node role="dialog" aria-label="Skin tone" class=dropdown.clone() style=format!("{FLOAT_CSS}overflow:visible;")>
                <div class=selector.clone()>{TONES.into_iter().enumerate().map(|(i,s)|view!{
                    <button type="button" class=button.clone() aria-label=TONE_NAMES[i] title=TONE_NAMES[i]
                        aria-pressed=move||(tone.get()==i).to_string() data-autofocus=flag(tone.get_untracked()==i)
                        data-active=move||flag(tone.get()==i) on:click=move|_|{
                            tone.set(i);opened.set(false);if let Some(f)=change{f.run(i);}
                            if let Some(el)=document().get_element_by_id(&key.get_value()){crate::dom::focus(&el);}
                        }>{s}</button>
                }).collect_view()}</div>
                <crate::FloatingArrow/>
            </div>
        })}
    }.into_any()
}

#[component]
pub fn EmojiPicker(
    #[prop(into)] data: Arc<EmojiData>,
    #[prop(optional)] on_emoji_select: Option<Callback<Emoji>>,
    #[prop(default = 9)] columns: usize,
    #[prop(optional)] emoji_size: Option<i32>,
    #[prop(default = true)] with_search: bool,
    #[prop(default = true)] with_category_nav: bool,
    #[prop(default = true)] with_preview: bool,
    #[prop(default = true)] with_skin_tone_selector: bool,
    #[prop(optional)] skin_tone: Option<RwSignal<usize>>,
    #[prop(optional)] default_skin_tone: usize,
    #[prop(optional)] on_skin_tone_change: Option<Callback<usize>>,
    #[prop(optional)] search_value: Option<RwSignal<String>>,
    #[prop(optional)] on_search_change: Option<Callback<String>>,
    #[prop(default="Search emojis".into(),into)] search_placeholder: String,
    #[prop(default="No emojis found".into(),into)] empty_search_content: String,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default = 300)] height: i32,
    #[prop(optional)] auto_focus: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let columns = columns.max(1);
    let [cell, fz, py, tone_size, tone_fz] = match size.as_str() {
        "xs" => [28, 16, 4, 20, 13],
        "md" => [36, 22, 7, 24, 16],
        "lg" => [42, 26, 8, 28, 18],
        "xl" => [48, 30, 10, 32, 20],
        _ => [32, 18, 5, 22, 14],
    };
    let cell = emoji_size.unwrap_or(cell).max(1);
    let fz = if emoji_size.is_some() {
        (cell as f64 * 0.6).round() as i32
    } else {
        fz
    };
    let mut vars = format!("--ep-columns:{columns};");
    for (key, value) in [
        ("emoji-size", cell),
        ("emoji-fz", fz),
        ("preview-py", py),
        ("skin-tone-size", tone_size),
        ("skin-tone-fz", tone_fz),
    ] {
        set(&mut vars, &format!("--ep-{key}"), &rem(value as f64));
    }
    let styles = styles.resolve("EmojiPicker");
    let data = StoredValue::new(data);
    let query = search_value.unwrap_or_else(|| RwSignal::new(String::new()));
    let tone = skin_tone.unwrap_or_else(|| RwSignal::new(default_skin_tone.min(5)));
    let model = Memo::new(move |_| {
        data.with_value(|d| query.with(|q| GridModel::new(d, q, columns, cell)))
    });
    let p = Picker {
        data,
        query,
        tone,
        model,
        active: RwSignal::new(0),
        keys: RwSignal::new(false),
        viewport: NodeRef::new(),
        search: NodeRef::new(),
        prefix: StoredValue::new(id("emoji")),
        styles: StoredValue::new(styles.clone()),
        select: on_emoji_select,
        change: on_search_change,
    };
    let scroll = RwSignal::new(0i32);
    let grid_id = id("emoji-grid");
    Effect::new(move |_| {
        query.track();
        p.active.set(0);
        p.keys.set(false);
        p.jump(0, 0, true);
        scroll.set(0);
    });
    Effect::new(move |_| {
        let Some(grid) = p.viewport.get() else {
            return;
        };
        let _ = grid.set_attribute("id", &grid_id);
        let has = model.with(|m| !m.keys.is_empty());
        let _ = grid.set_attribute("tabindex", if has { "0" } else { "-1" });
        let _ = grid.set_attribute("role", "grid");
        let _ = grid.set_attribute("aria-label", "Emojis");
        let _ = grid.set_attribute("aria-colcount", &columns.to_string());
        if let Some(search) = p.search.get() {
            let _ = search.set_attribute("role", "searchbox");
            if has {
                let _ = search.set_attribute("aria-controls", &grid_id);
            } else {
                let _ = search.remove_attribute("aria-controls");
            }
        }
        let active = p.active.get();
        let top = scroll.get();
        let live = p.keys.get()
            && model.with(|m| {
                m.row(active).is_some_and(|i| {
                    let row = &m.rows[m.lines[i]];
                    row.top + row.height >= top - 10 * cell && row.top <= top + height + 10 * cell
                })
            });
        let mut controls = vec![grid.unchecked_into::<web_sys::Element>()];
        if let Some(el) = p.search.get() {
            controls.push(el.unchecked_into());
        }
        for el in controls {
            if live {
                let _ = el.set_attribute("aria-activedescendant", &p.name(active));
            } else {
                let _ = el.remove_attribute("aria-activedescendant");
            }
        }
    });
    let search=with_search.then(||{
        let style=Styles::default().class("wrapper","mantine-EmojiPicker-searchInput").style("wrapper","--input-right-section-pointer-events:all");
        view!{<div class=styles.classes("search",css::SEARCH) style=styles.css("search","")>
            <Input value=query input_ref=p.search autofocus=auto_focus placeholder=search_placeholder.clone() aria_label=search_placeholder
                styles=style on_input=Callback::new(move|q|p.update(q)) on_keydown=Callback::new(move|e|p.navigate(e,true))/>
        </div>}
    });
    let nav=with_category_nav.then(||{
        let selected=RwSignal::new(0);
        let items=data.with_value(|d|d.categories.iter().filter(|group|group.emojis.iter().any(|id|d.emojis.contains_key(id)))
            .enumerate().map(|(i,group)|{
                let label=group.label.clone();let id=group.id.clone();let icon=category(&id).1.to_owned();
                view!{<button type="button" aria-label=label.clone() title=label class=styles.classes("categoryNavButton",&join(&["mantine-focus-auto",css::CATEGORY_NAV_BUTTON,c::unstyled_button::ROOT]))
                    tabindex=move||if i==selected.get(){0}else{-1} data-category-nav-button="true" on:focus=move|_|selected.set(i)
                    on:click=move|_|{
                        p.update(String::new());let id=id.clone();
                        queue_microtask(move||if let Some(row)=p.model.try_with_untracked(|m|m.rows.iter().find(|r|r.header.as_ref().is_some_and(|h|h.0==id)).cloned()).flatten(){
                            p.active.set(row.start);p.jump(row.top,0,true);
                        });
                    }>{icon}</button>}
            }).collect_view());
        view!{<div class=styles.classes("categoryNav",css::CATEGORY_NAV) data-category-nav="true"
            on:keydown=move|e|crate::dom::navigate(&e,"[data-category-nav]","[data-category-nav-button]",false,true,false)>{items}</div>}
    });
    let empty = styles.classes("empty", css::EMPTY);
    let visible = Memo::new(move |_| {
        let top = scroll.get();
        model.with(|m| {
            let start = m
                .rows
                .partition_point(|r| r.top + r.height < top)
                .saturating_sub(10);
            let end = (m.rows.partition_point(|r| r.top <= top + height) + 10).min(m.rows.len());
            start..end
        })
    });
    let grid = move || {
        if model.with(|m| m.keys.is_empty()) {
            return view! {<div class=empty.clone()>{empty_search_content.clone()}</div>}
                .into_any();
        }
        view!{<div style=format!("height:{}px;width:100%;position:relative",model.with(|m|m.height))>
            {move||model.with(|m|m.rows[visible.get()].iter().map(|r|p.row(r,columns)).collect_view())}
        </div>}.into_any()
    };
    let scroll_styles = Styles::default()
        .class("root", styles.classes("content", css::CONTENT))
        .style("root", styles.css("content", ""));
    let preview = Memo::new(move |_| p.emoji(p.active.get(), tone.get()));
    let footer=(with_preview||with_skin_tone_selector).then(||view!{
        <div class=styles.classes("preview",css::PREVIEW) role="group" aria-label="Emoji preview">
            {with_preview.then(||view!{
                <span class=styles.classes("previewEmoji",css::PREVIEW_EMOJI)>{move||preview.get().map(|v|v.emoji)}</span>
                <span class=styles.classes("previewName",css::PREVIEW_NAME)>{move||preview.get().map(|v|v.name)}</span>
            })}
            {with_skin_tone_selector.then(||skin_tone_button(tone,on_skin_tone_change,&styles))}
        </div>
    });
    view! {<div class=styles.classes("root",css::ROOT) style=styles.css("root",&vars)>
        {search}{nav}
        <ScrollArea viewport_ref=p.viewport styles=scroll_styles scrollbars="y" height=format!("{height}px")
            on_scroll_position_change=Callback::new(move|s:ScrollPosition|scroll.set(s.y)) on:keydown=move|e|p.navigate(e,false)>
            {grid}
        </ScrollArea>
        {footer}
    </div>}
}

#[component]
pub fn EmojiPickerPopover(
    #[prop(into)] data: Arc<EmojiData>,
    #[prop(optional)] opened: Option<RwSignal<bool>>,
    #[prop(optional)] default_opened: bool,
    #[prop(optional)] on_opened_change: Option<Callback<bool>>,
    #[prop(optional)] on_emoji_select: Option<Callback<Emoji>>,
    #[prop(optional)] skin_tone: Option<RwSignal<usize>>,
    #[prop(optional)] default_skin_tone: usize,
    #[prop(optional)] on_skin_tone_change: Option<Callback<usize>>,
    #[prop(default = "bottom-start")] position: &'static str,
    #[prop(default = true)] close_on_select: bool,
    #[prop(default = 9)] columns: usize,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let tone = skin_tone.unwrap_or_else(|| RwSignal::new(default_skin_tone));
    let opened = opened.unwrap_or_else(|| RwSignal::new(default_opened));
    let changed = Callback::new(move |v| {
        if let Some(cb) = on_opened_change {
            cb.run(v);
        }
    });
    let select = Callback::new(move |item| {
        if let Some(f) = on_emoji_select {
            f.run(item);
        }
        if close_on_select {
            opened.set(false);
            changed.run(false);
        }
    });
    view! {<Popover opened position offset=5.0 trap_focus=true return_focus=true on_change=changed
        styles=Styles::default().class("dropdown",c::emoji_picker_popover::DROPDOWN)>
        <PopoverTarget>{children()}</PopoverTarget>
        <PopoverDropdown>
            <EmojiPicker data=data.clone() size=size.clone() styles=styles.clone() columns skin_tone=tone auto_focus=true
                on_skin_tone_change=Callback::new(move|v|if let Some(f)=on_skin_tone_change{f.run(v);}) on_emoji_select=select/>
        </PopoverDropdown>
    </Popover>}
}
#[component]
pub fn EmojiPickerInput(
    #[prop(into)] data: Arc<EmojiData>,
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] opened: Option<RwSignal<bool>>,
    #[prop(optional)] default_opened: bool,
    #[prop(optional)] on_opened_change: Option<Callback<bool>>,
    #[prop(optional)] on_emoji_select: Option<Callback<Emoji>>,
    #[prop(optional)] skin_tone: Option<RwSignal<usize>>,
    #[prop(optional)] default_skin_tone: usize,
    #[prop(default = true)] close_on_select: bool,
    #[prop(default = "bottom-start")] position: &'static str,
    #[prop(optional)] clearable: bool,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(optional, into)] success: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional)] required: bool,
    #[prop(default = 9)] columns: usize,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let tone = skin_tone.unwrap_or_else(|| RwSignal::new(default_skin_tone));
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let opened = opened.unwrap_or_else(|| RwSignal::new(default_opened));
    let locked = move || disabled.get() || readonly.get();
    let change = move |next: bool| {
        if next && locked() {
            return;
        }
        if opened.get_untracked() == next {
            return;
        }
        opened.set(next);
        if let Some(f) = on_opened_change {
            f.run(next);
        }
    };
    let set_value = move |next: String| {
        value.set(next.clone());
        if let Some(f) = on_change {
            f.run(next);
        }
    };
    let field = Field {
        name: "EmojiPickerInput",
        id: id.unwrap_or_else(|| crate::theme::id("emoji-input")),
        label,
        description,
        error,
        success,
        size,
        variant,
        radius,
        disabled,
        required,
        styles: styles.resolve("EmojiPickerInput"),
    };
    let key = StoredValue::new(field.id.clone());
    let recent = RwSignal::new(None::<Emoji>);
    let source = StoredValue::new(data.clone());
    let selected = Memo::new(move |_| {
        let id = value.get();
        recent
            .get()
            .filter(|e| e.id == id)
            .or_else(|| source.with_value(|d| d.emojis.get(&id).cloned()))
    });
    let focus = move || {
        if let Some(el) = document().get_element_by_id(&key.get_value()) {
            crate::dom::focus(&el);
        }
    };
    let select = Callback::new(move |item: Emoji| {
        recent.set(Some(item.clone()));
        set_value(item.id.clone());
        if let Some(f) = on_emoji_select {
            f.run(item);
        }
        if close_on_select {
            change(false);
            focus();
        }
    });
    let popover = NodeRef::new();
    let mut config = Floating::at(field.id.clone(), position);
    config.width = String::new();
    config.max_height = f64::INFINITY;
    config.trap_focus = true;
    config.return_focus = true;
    config.attach(
        popover,
        opened.into(),
        Callback::new(move |_| change(false)),
    );
    Effect::new(move |_| {
        if locked() {
            change(false);
        }
    });
    let dropdown_class = field.styles.classes(
        "dropdown",
        &join(&[c::popover::DROPDOWN, field_css::DROPDOWN]),
    );
    let right = crate::input::RightSection::when(
        move || clearable && selected.with(Option::is_some) && !locked(),
        move || {
            view! {
                <InputClearButton aria_label="Clear emoji" attr:data-clear="true" on_clear=Callback::new(move|_|{
                    recent.set(None);set_value(String::new());focus();
                })/>
            }
        },
    );
    let content = move || {
        if let Some(emoji) = selected.get() {
            view!{<span class=field_css::INPUT_VALUE><span class=field_css::INPUT_EMOJI>{emoji.emoji}</span><span class=field_css::INPUT_EMOJI_NAME>{emoji.name}</span></span>}.into_any()
        } else {
            let placeholder = placeholder.clone();
            view! {<InputPlaceholder>{placeholder}</InputPlaceholder>}.into_any()
        }
    };
    let control = view! {<button id=field.id.clone() type="button" class=field.class("input",c::input::INPUT) style=field.styles.css("input","")
    data-variant=field.variant.clone() data-error=move||flag(!error.with(String::is_empty))
    disabled=move||disabled.get() aria-disabled=move||flag(locked()) aria-expanded=move||opened.get().to_string()
    aria-describedby=field.described() aria-haspopup="dialog" on:click=move|_|change(!opened.get_untracked())>{content}</button>};
    let control = field.wrap(control.into_any(), None, right, false, true);
    view! {{control}
        {opt(name).map(|n|view!{<input type="hidden" name=n value=move||value.get() disabled=move||disabled.get()/>})}
        {move||opened.get().then(||view!{
            <div role="dialog" aria-label="Choose emoji" popover="manual" node_ref=popover class=dropdown_class.clone() style=FLOAT_CSS>
                <EmojiPicker data=data.clone() skin_tone=tone auto_focus=true columns on_emoji_select=select/>
            </div>
        })}
    }
}
