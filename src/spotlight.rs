use crate::{
    Highlight, Input, InputProps, ModalBody, ModalContent, ModalOverlay, ModalRoot,
    classes::{spotlight as css, unstyled_button},
    theme::*,
};
use gloo_events::{EventListener, EventListenerOptions};
use leptos::{context::Provider, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, KeyboardEvent};

#[derive(Clone, Copy)]
pub struct SpotlightStore {
    pub opened: RwSignal<bool>,
    pub query: RwSignal<String>,
    pub selected: RwSignal<Option<String>>,
    pub empty: RwSignal<bool>,
    list: StoredValue<String>,
}
impl Default for SpotlightStore {
    fn default() -> Self {
        Self {
            opened: RwSignal::new(false),
            query: RwSignal::new(String::new()),
            selected: RwSignal::new(None),
            empty: RwSignal::new(false),
            list: StoredValue::new(id("spotlight-list")),
        }
    }
}
pub fn create_spotlight() -> SpotlightStore {
    SpotlightStore::default()
}
pub fn use_spotlight() -> SpotlightStore {
    expect_context()
}
impl SpotlightStore {
    pub fn open(self) {
        self.selected.set(None);
        self.opened.set(true);
    }
    pub fn close(self) {
        self.opened.set(false);
    }
    pub fn toggle(self) {
        if self.opened.get_untracked() {
            self.close();
        } else {
            self.open();
        }
    }
    pub fn set_query(self, query: impl Into<String>) {
        self.query.set(query.into());
    }
    pub fn list_id(self) -> String {
        self.list.get_value()
    }
    fn items(self) -> Vec<HtmlElement> {
        let Some(root) = document().get_element_by_id(&self.list_id()) else {
            return vec![];
        };
        let all = root
            .query_selector_all("[data-action]:not(:disabled):not([hidden])")
            .unwrap();
        (0..all.length())
            .filter_map(|i| all.get(i)?.dyn_into::<HtmlElement>().ok())
            .collect()
    }
    fn choose(self, item: &HtmlElement) {
        self.selected.set(Some(item.id()));
        let opts = web_sys::ScrollIntoViewOptions::new();
        opts.set_block(web_sys::ScrollLogicalPosition::Nearest);
        item.scroll_into_view_with_scroll_into_view_options(&opts);
    }
    pub fn select(self, index: usize) {
        let list = self.items();
        if let Some(el) = list.get(index) {
            self.choose(el);
        } else {
            self.selected.set(None);
        }
    }
    fn advance(self, step: i32) {
        let list = self.items();
        if list.is_empty() {
            return;
        }
        let current = self.selected.get_untracked();
        let idx = list
            .iter()
            .position(|v| Some(v.id()) == current)
            .map(|i| i as i32)
            .unwrap_or(if step > 0 { -1 } else { 0 });
        self.choose(&list[(idx + step).rem_euclid(list.len() as i32) as usize]);
    }
    pub fn next(self) {
        self.advance(1);
    }
    pub fn previous(self) {
        self.advance(-1);
    }
    pub fn trigger(self) {
        if let Some(id) = self.selected.get_untracked()
            && let Some(el) = self.items().into_iter().find(|e| e.id() == id)
        {
            el.click();
        }
    }
    fn refresh(self) {
        queue_microtask(move || {
            if self.opened.try_get_untracked() != Some(true) {
                return;
            }
            let items = self.items();
            self.empty
                .set(items.is_empty() && !self.query.with_untracked(|q| q.trim().is_empty()));
            if let Some(first) = items.first() {
                self.choose(first);
            } else {
                self.selected.set(None);
            }
        });
    }
}

#[derive(Clone, Default)]
pub struct SpotlightEntry {
    pub id: String,
    pub label: String,
    pub description: String,
    pub keywords: Vec<String>,
    pub group: String,
    pub disabled: bool,
    pub close_on_trigger: Option<bool>,
    pub on_trigger: Option<Callback<()>>,
    pub left_section: Option<ViewFn>,
    pub right_section: Option<ViewFn>,
    pub content: Option<ViewFn>,
}
impl SpotlightEntry {
    pub fn new(label: impl Into<String>, on_trigger: Callback<()>) -> Self {
        Self {
            label: label.into(),
            on_trigger: Some(on_trigger),
            ..Self::default()
        }
    }
}

pub fn default_spotlight_filter(query: &str, actions: &[SpotlightEntry]) -> Vec<SpotlightEntry> {
    let needle = query.trim().to_lowercase();
    let mut labels = Vec::new();
    let mut related = Vec::new();
    for item in actions {
        if item.label.to_lowercase().contains(&needle) {
            labels.push(item.clone());
        } else if item.description.to_lowercase().contains(&needle)
            || item
                .keywords
                .iter()
                .any(|word| word.to_lowercase().contains(&needle))
        {
            related.push(item.clone());
        }
    }
    labels.extend(related);
    let mut groups = Vec::<Vec<SpotlightEntry>>::new();
    for item in labels {
        if !item.group.is_empty()
            && let Some(existing) = groups.iter_mut().find(|g| g[0].group == item.group)
        {
            existing.push(item);
        } else {
            groups.push(vec![item]);
        }
    }
    groups.into_iter().flatten().collect()
}

#[derive(Clone)]
struct SpotlightContext {
    store: SpotlightStore,
    close_on_action: bool,
    styles: Styles,
    change: Option<Callback<String>>,
}
fn hotkey(e: &KeyboardEvent, shortcut: &str) -> bool {
    shortcut.split(',').any(|s| {
        let spec = s.to_lowercase();
        let keys = spec.split('+').map(str::trim).collect::<Vec<_>>();
        let Some(key) = keys.last() else { return false };
        let modifier = keys.contains(&"mod");
        let control = keys.contains(&"ctrl") || keys.contains(&"control");
        let meta = keys.contains(&"meta") || keys.contains(&"cmd");
        e.key().eq_ignore_ascii_case(key)
            && keys.contains(&"alt") == e.alt_key()
            && keys.contains(&"shift") == e.shift_key()
            && if modifier {
                e.meta_key() || e.ctrl_key()
            } else {
                control == e.ctrl_key() && meta == e.meta_key()
            }
    })
}
#[component]
pub fn SpotlightRoot(
    #[prop(optional)] store: Option<SpotlightStore>,
    #[prop(default="mod + K".into(),into)] shortcut: String,
    #[prop(default = true)] clear_query_on_close: bool,
    #[prop(default = true)] close_on_action_trigger: bool,
    #[prop(optional)] scrollable: bool,
    #[prop(default = 400.)] max_height: f64,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] force_opened: bool,
    #[prop(optional)] on_query_change: Option<Callback<String>>,
    #[prop(optional)] on_spotlight_open: Option<Callback<()>>,
    #[prop(optional)] on_spotlight_close: Option<Callback<()>>,
    #[prop(default="600".into(),into)] size: String,
    #[prop(default="80".into(),into)] y_offset: String,
    #[prop(default = 200)] duration: u64,
    #[prop(default="Spotlight".into(),into)] aria_label: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let store = store.or_else(use_context).unwrap_or_default();
    let styles = styles.resolve("Spotlight");
    if force_opened {
        store.open();
    }
    if !shortcut.is_empty() {
        StoredValue::new_local(EventListener::new_with_options(
            &document(),
            "keydown",
            EventListenerOptions::enable_prevent_default(),
            move |e| {
                let e = e.unchecked_ref::<KeyboardEvent>();
                if e.default_prevented()
                    || e.is_composing()
                    || e.repeat()
                    || disabled.get_untracked()
                {
                    return;
                }
                if let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok())
                    && target
                        .closest("input,textarea,select,[contenteditable=true]")
                        .ok()
                        .flatten()
                        .is_some()
                {
                    return;
                }
                if hotkey(e, &shortcut) {
                    e.prevent_default();
                    store.toggle();
                }
            },
        ));
    }
    let opened = Signal::derive(move || !disabled.get() && (force_opened || store.opened.get()));
    Effect::new(move |prev: Option<bool>| {
        let active = opened.get();
        if prev != Some(active) {
            if active {
                store.refresh();
                if let Some(cb) = on_spotlight_open {
                    cb.run(());
                }
            } else if prev.is_some() {
                store.selected.set(None);
                store.empty.set(false);
                if clear_query_on_close {
                    store.query.set(String::new());
                    if let Some(cb) = on_query_change {
                        cb.run(String::new());
                    }
                }
                if let Some(cb) = on_spotlight_close {
                    cb.run(());
                }
            }
        }
        active
    });
    Effect::new(move |_| {
        store.query.track();
        if store.opened.get_untracked() {
            store.refresh();
        }
    });
    let ctx = SpotlightContext {
        store,
        styles: styles.clone(),
        close_on_action: close_on_action_trigger,
        change: on_query_change,
    };
    let mut modal = Styles::default();
    for (key, class) in [
        ("root", css::ROOT),
        ("content", css::CONTENT),
        ("body", css::BODY),
    ] {
        modal = modal
            .class(key, styles.classes(key, class))
            .style(key, styles.css(key, ""));
    }
    if scrollable {
        modal = modal.var("--spotlight-max-height", &rem(max_height));
    }
    view! {<Provider value=ctx><Provider value=store>
        <ModalRoot opened aria_label size offset=y_offset duration padding="0" styles=modal
            on_close=Callback::new(move|_|store.close()) attr:data-scrollable=flag(scrollable)>
            <ModalOverlay blur="7"/><ModalContent><ModalBody>{children()}</ModalBody></ModalContent>
        </ModalRoot>
    </Provider></Provider>}
}

#[component]
pub fn SpotlightSearch(
    #[prop(default="lg".into(),into)] size: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(default="Search".into(),into)] aria_label: String,
    #[prop(optional, into)] left_section: Option<ViewFnOnce>,
    #[prop(optional, into)] right_section: Option<ViewFnOnce>,
    #[prop(optional)] on_keydown: Option<Callback<KeyboardEvent>>,
) -> impl IntoView {
    let ctx = expect_context::<SpotlightContext>();
    let store = ctx.store;
    let node = NodeRef::<leptos::html::Input>::new();
    let key = Callback::new(move |e: KeyboardEvent| {
        if let Some(f) = on_keydown {
            f.run(e.clone());
        }
        if e.default_prevented() || e.is_composing() {
            return;
        }
        match e.key().as_str() {
            "ArrowDown" => store.next(),
            "ArrowUp" => store.previous(),
            "Enter" => store.trigger(),
            _ => return,
        }
        e.prevent_default();
        e.stop_propagation();
    });
    let change = Callback::new(move |q: String| {
        if let Some(f) = ctx.change {
            f.run(q);
        }
    });
    let styles = Styles::default()
        .class("input", ctx.styles.classes("search", css::SEARCH))
        .style("input", ctx.styles.css("search", ""));
    Effect::new(move |_| {
        if let Some(el) = node.get() {
            let _ = el.set_attribute("role", "combobox");
            let _ = el.set_attribute("aria-controls", &store.list_id());
            let _ = el.set_attribute("aria-expanded", &store.opened.get().to_string());
            if let Some(selected) = store.selected.get() {
                let _ = el.set_attribute("aria-activedescendant", &selected);
            } else {
                let _ = el.remove_attribute("aria-activedescendant");
            }
        }
    });
    let mut field = InputProps::builder()
        .value(store.query)
        .size(size)
        .aria_label(aria_label)
        .placeholder(placeholder)
        .on_keydown(key)
        .on_input(change)
        .autofocus(true)
        .input_ref(node)
        .autocomplete("off")
        .styles(styles)
        .build();
    field.left_section = left_section;
    field.right_section = right_section;
    Input(field)
}
#[component]
pub fn SpotlightActionsList(children: Children) -> impl IntoView {
    let ctx = expect_context::<SpotlightContext>();
    let store = ctx.store;
    let list = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        if let Some(node) = list.get() {
            crate::dom::watch_children(&node, move || store.refresh());
        }
    });
    view! {<div node_ref=list role="listbox" id=store.list_id() class=ctx.styles.classes("actionsList",css::ACTIONS_LIST)
    style=ctx.styles.css("actionsList","overflow-y:auto")>{children()}</div>}
}

#[component]
pub fn SpotlightActionsGroup(#[prop(into)] label: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<SpotlightContext>();
    let vars = format!(
        "--spotlight-label:{}",
        serde_json::to_string(&label).unwrap()
    );
    view! {<div role="group" aria-label=label class=ctx.styles.classes("actionsGroup",css::ACTIONS_GROUP) style=ctx.styles.css("actionsGroup",&vars)>{children()}</div>}
}
#[component]
pub fn SpotlightEmpty(children: Children) -> impl IntoView {
    let ctx = expect_context::<SpotlightContext>();
    view! {<div class=ctx.styles.classes("empty",css::EMPTY) style=ctx.styles.css("empty","")>{children()}</div>}
}
#[component]
pub fn SpotlightFooter(children: Children) -> impl IntoView {
    let ctx = expect_context::<SpotlightContext>();
    view! {<div class=ctx.styles.classes("footer",css::FOOTER) style=ctx.styles.css("footer","")>{children()}</div>}
}

fn action(
    entry: SpotlightEntry,
    highlight: bool,
    color: String,
    dimmed: bool,
    content: Option<AnyView>,
) -> AnyView {
    let ctx = expect_context::<SpotlightContext>();
    let store = ctx.store;
    let key = StoredValue::new(opt(entry.id).unwrap_or_else(|| id("spotlight-action")));
    let selected = move || {
        store
            .selected
            .with(|v| v.as_deref() == Some(&key.get_value()))
    };
    let close = entry.close_on_trigger.unwrap_or(ctx.close_on_action);
    let section = |position, icon: Option<ViewFn>| {
        icon.map(|v|view!{
        <span data-dimmed=flag(dimmed) data-position=position class=ctx.styles.classes("actionSection",css::ACTION_SECTION)>{v.run()}</span>
    })
    };
    let middle=content.or_else(||entry.content.map(|v|v.run())).unwrap_or_else(||{
        let label=if highlight{
            view!{<Highlight text=entry.label highlight=Signal::derive(move||vec![store.query.get()]) color/>}.into_any()
        }else{entry.label.into_any()};
        view!{
            {section("left",entry.left_section)}
            <span class=ctx.styles.classes("actionBody",css::ACTION_BODY)>
                <span class=ctx.styles.classes("actionLabel",css::ACTION_LABEL)>{label}</span>
                <span class=ctx.styles.classes("actionDescription",css::ACTION_DESCRIPTION)>{entry.description}</span>
            </span>
            {section("right",entry.right_section)}
        }.into_any()
    });
    view!{<button type="button" tabindex="-1" id=key.get_value() data-action="true" role="option" disabled=entry.disabled
        class=ctx.styles.classes("action",&join(&[unstyled_button::ROOT,css::ACTION])) style=ctx.styles.css("action","")
        data-selected=move||flag(selected()) aria-selected=move||selected().to_string()
        on:mousedown=move|e|e.prevent_default() on:pointermove=move|_|if !entry.disabled{store.selected.set(Some(key.get_value()));}
        on:click=move|_|{
            if let Some(f)=entry.on_trigger{f.run(());}
            if close{store.close();}
        }>{middle}</button>}.into_any()
}
#[component]
pub fn SpotlightAction(
    #[prop(optional, into)] id: String,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] left_section: Option<ViewFn>,
    #[prop(optional, into)] right_section: Option<ViewFn>,
    #[prop(default = true)] dimmed_sections: bool,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] highlight_query: bool,
    #[prop(default="yellow".into(),into)] highlight_color: String,
    #[prop(optional)] close_on_trigger: Option<bool>,
    #[prop(optional)] on_trigger: Option<Callback<()>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    action(
        SpotlightEntry {
            id,
            label,
            description,
            left_section,
            right_section,
            disabled,
            close_on_trigger,
            on_trigger,
            ..Default::default()
        },
        highlight_query,
        highlight_color,
        dimmed_sections,
        children.map(|f| f()),
    )
}
#[component]
pub fn Spotlight(
    #[prop(into)] actions: Signal<Vec<SpotlightEntry>>,
    #[prop(optional)] store: Option<SpotlightStore>,
    #[prop(default="mod + K".into(),into)] shortcut: String,
    #[prop(default = true)] clear_query_on_close: bool,
    #[prop(default = true)] close_on_action_trigger: bool,
    #[prop(optional)] scrollable: bool,
    #[prop(default = 400.)] max_height: f64,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] force_opened: bool,
    #[prop(default=usize::MAX)] limit: usize,
    #[prop(optional)] highlight_query: bool,
    #[prop(optional, into)] placeholder: String,
    #[prop(default="Nothing found".into(),into)] nothing_found: String,
    #[prop(optional)] filter: Option<Callback<(String, Vec<SpotlightEntry>), Vec<SpotlightEntry>>>,
    #[prop(optional)] on_query_change: Option<Callback<String>>,
    #[prop(optional)] on_spotlight_open: Option<Callback<()>>,
    #[prop(optional)] on_spotlight_close: Option<Callback<()>>,
    #[prop(default = 200)] duration: u64,
    #[prop(default="600".into(),into)] size: String,
    #[prop(default="80".into(),into)] y_offset: String,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let store = store.or_else(use_context).unwrap_or_default();
    let list = move || {
        let q = store.query.get();
        let mut items = if let Some(f) = filter {
            f.run((q, actions.get()))
        } else {
            actions.with(|s| default_spotlight_filter(&q, s))
        };
        items.truncate(limit);
        if items.is_empty() {
            let empty = nothing_found.clone();
            return view! {<SpotlightEmpty>{empty}</SpotlightEmpty>}.into_any();
        }
        let mut nodes = Vec::new();
        for group in items.chunk_by(|a, b| a.group == b.group) {
            let content = group
                .iter()
                .cloned()
                .map(|entry| action(entry, highlight_query, "yellow".into(), true, None))
                .collect_view();
            if group[0].group.is_empty() {
                nodes.push(content.into_any());
            } else {
                nodes.push(view!{<SpotlightActionsGroup label=group[0].group.clone()>{content}</SpotlightActionsGroup>}.into_any());
            }
        }
        nodes.into_any()
    };
    view! {<SpotlightRoot store shortcut clear_query_on_close close_on_action_trigger scrollable max_height disabled force_opened duration size y_offset styles
        on_query_change=Callback::new(move|q|if let Some(f)=on_query_change{f.run(q)})
        on_spotlight_open=Callback::new(move|_|if let Some(f)=on_spotlight_open{f.run(())})
        on_spotlight_close=Callback::new(move|_|if let Some(f)=on_spotlight_close{f.run(())})>
        <SpotlightSearch placeholder/><SpotlightActionsList>{list}</SpotlightActionsList>
        {children.map(|f|f())}
    </SpotlightRoot>}
}
