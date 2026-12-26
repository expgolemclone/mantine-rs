use crate::{
    ComboboxChevron, InputClearSection, Pill, ScrollAreaAutosize,
    classes::{self as c, combobox as css},
    floating::{FLOAT_CSS, Floating},
    input::{Choice, Field, RightSection},
    theme::*,
};
use leptos::{context::Provider, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, KeyboardEvent};

#[derive(Clone, Copy)]
pub struct ComboboxStore {
    pub opened: RwSignal<bool>,
    pub selected: RwSignal<Option<String>>,
    // Pointer-opened Select navigates from the checked row without highlighting it.
    active: StoredValue<Option<String>>,
    target: StoredValue<String>,
    list: StoredValue<String>,
    width: StoredValue<String>,
    wrap: bool,
    change: Option<Callback<bool>>,
}
impl ComboboxStore {
    pub fn new() -> Self {
        Self {
            opened: RwSignal::new(false),
            selected: RwSignal::new(None),
            active: StoredValue::new(None),
            target: StoredValue::new(id("target")),
            list: StoredValue::new(id("options")),
            width: StoredValue::new("target".to_string()),
            wrap: true,
            change: None,
        }
    }
    pub fn open(self) {
        if !self.opened.get_untracked() {
            self.opened.set(true);
            if let Some(f) = self.change {
                f.run(true);
            }
        }
    }
    pub fn close(self) {
        if self.opened.get_untracked() {
            self.opened.set(false);
            self.reset_selected_option();
            if let Some(f) = self.change {
                f.run(false);
            }
        }
    }
    pub fn toggle(self) {
        if self.opened.get_untracked() {
            self.close()
        } else {
            self.open()
        }
    }
    pub fn set_dropdown_width(self, width: impl Into<String>) {
        self.width.set_value(width.into());
    }
    pub fn set_target_id(self, target: impl Into<String>) {
        self.target.set_value(target.into());
    }
    pub fn target_id(self) -> String {
        self.target.get_value()
    }
    pub fn list_id(self) -> String {
        self.list.get_value()
    }
    pub fn focus_target(self) {
        if let Some(el) = document().get_element_by_id(&self.target_id()) {
            crate::dom::focus(&el);
        }
    }
    pub fn reset_selected_option(self) {
        self.selected.set(None);
        self.active.set_value(None);
    }
    fn current(self) -> Option<String> {
        self.selected
            .get_untracked()
            .or_else(|| self.active.get_value())
    }
    fn options(self) -> Vec<HtmlElement> {
        let Some(list) = document().get_element_by_id(&self.list_id()) else {
            return Vec::new();
        };
        let options = list
            .query_selector_all("[data-combobox-option]:not([data-combobox-disabled])")
            .unwrap();
        (0..options.length())
            .filter_map(|i| options.item(i)?.dyn_into::<HtmlElement>().ok())
            .collect()
    }
    fn highlight(self, el: &HtmlElement) {
        self.selected.set(Some(el.id()));
        Self::scroll_to(el);
    }
    fn scroll_to(el: &HtmlElement) {
        let opts = web_sys::ScrollIntoViewOptions::new();
        opts.set_block(web_sys::ScrollLogicalPosition::Nearest);
        opts.set_inline(web_sys::ScrollLogicalPosition::Nearest);
        el.scroll_into_view_with_scroll_into_view_options(&opts);
    }
    pub fn select_option(self, index: usize) {
        if let Some(el) = self.options().get(index) {
            self.highlight(el);
        }
    }
    pub fn select_active_option(self) {
        let options = self.options();
        if let Some(el) = options
            .iter()
            .find(|o| o.has_attribute("data-combobox-active"))
            .or_else(|| options.first())
        {
            self.highlight(el);
        }
    }
    fn advance(self, delta: i32) {
        let nodes = self.options();
        let n = nodes.len() as i32;
        if n == 0 {
            return;
        }
        let current = self.current();
        let index = nodes
            .iter()
            .position(|o| current.as_ref() == Some(&o.id()))
            .map_or(if delta > 0 { 0 } else { n - 1 }, |i| {
                if self.wrap {
                    (i as i32 + delta).rem_euclid(n)
                } else {
                    (i as i32 + delta).clamp(0, n - 1)
                }
            });
        self.highlight(&nodes[index as usize]);
    }
    pub fn select_next_option(self) {
        self.advance(1);
    }
    pub fn select_previous_option(self) {
        self.advance(-1);
    }
    pub fn click_selected_option(self) -> bool {
        if let Some(el) = self
            .current()
            .and_then(|id| document().get_element_by_id(&id))
            && !el.has_attribute("data-combobox-disabled")
        {
            el.unchecked_ref::<HtmlElement>().click();
            true
        } else {
            false
        }
    }
    pub fn handle_key(self, e: &KeyboardEvent, editable: bool) -> bool {
        if e.is_composing() || e.ctrl_key() || e.meta_key() {
            return false;
        }
        let open = self.opened.get_untracked();
        let key = e.key();
        match key.as_str() {
            "ArrowUp" | "ArrowDown" => {
                self.open();
                let delta = if key == "ArrowUp" { -1 } else { 1 };
                queue_microtask(move || {
                    if self.opened.try_get_untracked() == Some(true) {
                        if open {
                            self.advance(delta);
                        } else {
                            self.select_active_option();
                        }
                    }
                });
            }
            "Home" | "End" if open && !editable => {
                let nodes = self.options();
                if let Some(el) = if key == "Home" {
                    nodes.first()
                } else {
                    nodes.last()
                } {
                    self.highlight(el);
                }
            }
            " " if !editable => self.toggle(),
            "Enter" if e.key_code() != 229 => {
                if open && self.current().is_some() {
                    self.click_selected_option();
                } else if !editable {
                    self.open();
                } else {
                    return false;
                }
            }
            "Escape" if open => self.close(),
            "Tab" => {
                self.close();
                return false;
            }
            _ => return false,
        }
        e.prevent_default();
        e.stop_propagation();
        true
    }
}
impl Default for ComboboxStore {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone)]
struct ComboContext {
    store: ComboboxStore,
    submit: Option<Callback<String>>,
    size: String,
    styles: Styles,
    position: &'static str,
    height: f64,
}
#[component]
pub fn Combobox(
    #[prop(optional)] store: ComboboxStore,
    #[prop(optional)] on_option_submit: Option<Callback<String>>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default = "bottom")] position: &'static str,
    #[prop(default = 220.)] max_dropdown_height: f64,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let ctx = ComboContext {
        store,
        submit: on_option_submit,
        size,
        styles: styles.resolve("Combobox"),
        position,
        height: max_dropdown_height,
    };
    view! {<Provider value=ctx>{children()}</Provider>}
}
pub use Combobox as ComboboxPopover;
pub use ComboboxProps as ComboboxPopoverProps;

#[component]
pub fn ComboboxTarget(
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<ComboContext>();
    let store = ctx.store;
    view! {<button type="button" id=store.target_id() class=join(&["mantine-focus-auto",c::unstyled_button::ROOT])
        role="combobox" aria-haspopup="listbox" aria-controls=store.list_id()
        aria-expanded=move||store.opened.get().to_string() aria-activedescendant=move||store.selected.get()
        disabled=move||disabled.get() on:click=move|_|store.toggle() on:keydown=move|e|{store.handle_key(&e,false);}>
        {children()}
    </button>}
}

fn option_vars(size: &str) -> String {
    format!(
        "--combobox-option-fz:{};--combobox-option-padding:{};",
        font_size(size),
        size_var("combobox-option-padding", size)
    )
}

pub(crate) fn dropdown(
    store: ComboboxStore,
    position: &'static str,
    max_height: f64,
    size: &str,
    styles: &Styles,
    options_hidden: Option<Signal<bool>>,
    content: impl Fn() -> AnyView + Send + Sync + 'static,
) -> AnyView {
    let node = NodeRef::<leptos::html::Div>::new();
    let mut config = Floating::at(store.target_id(), position);
    config.width = store.width.get_value();
    config.offset = 8.;
    config.max_height = max_height;
    config.attach(
        node,
        store.opened.into(),
        Callback::new(move |_| store.close()),
    );
    let vars = format!("{FLOAT_CSS}{}", option_vars(size));
    let style = styles.css("dropdown", &vars);
    let class = styles.classes("dropdown", &join(&[c::popover::DROPDOWN, css::DROPDOWN]));
    (move||store.opened.get().then(||view!{
        <div node_ref=node class=class.clone() style=style.clone() popover="manual" data-fixed="true"
            role="presentation" data-composed=flag(options_hidden.is_some())
            data-hidden=move||flag(options_hidden.is_some_and(|hidden|hidden.get()))
            on:mousedown=move|e|{if !event_target::<web_sys::Element>(&e).matches("input,textarea").unwrap_or(false){e.prevent_default();}}>
            {content()}
        </div>
    })).into_any()
}

#[component]
pub fn ComboboxDropdown(children: ChildrenFn) -> impl IntoView {
    let ctx = expect_context::<ComboContext>();
    dropdown(
        ctx.store,
        ctx.position,
        ctx.height,
        &ctx.size,
        &ctx.styles,
        None,
        move || children(),
    )
}
#[component]
pub fn ComboboxOptions(
    #[prop(optional, into)] aria_label: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<ComboContext>();
    view! {<div id=ctx.store.list_id() class=ctx.styles.classes("options",css::OPTIONS)
    style=ctx.styles.css("options",&option_vars(&ctx.size)) role="listbox" aria-label=opt(aria_label)>{children()}</div>}
}

#[component]
pub fn ComboboxOption(
    #[prop(into)] value: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] active: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<ComboContext>();
    let store = ctx.store;
    let id = StoredValue::new(id("option"));
    let class = ctx.styles.classes("option", css::OPTION);
    view! {<div role="option" id=id.get_value() class=class data-combobox-option=""
        aria-selected=move||active.get().to_string() data-combobox-active=move||flag(active.get())
        data-combobox-selected=move||flag(store.selected.get()==Some(id.get_value()))
        aria-disabled=move||flag(disabled.get()) data-combobox-disabled=move||flag(disabled.get())
        on:click=move|_|if !disabled.get_untracked()&&let Some(f)=ctx.submit{f.run(value.clone());}>
        {children()}
    </div>}
}
macro_rules! part {
    ($name:ident,$key:ident) => {
        #[component]
        pub fn $name(children: Children) -> impl IntoView {
            view! {<div class=css::$key>{children()}</div>}
        }
    };
}
part!(ComboboxHeader, HEADER);
part!(ComboboxFooter, FOOTER);
part!(ComboboxEmpty, EMPTY);

#[component]
pub fn ComboboxGroup(#[prop(optional, into)] label: String, children: Children) -> impl IntoView {
    let label = opt(label);
    let aria = label.clone();
    view! {<div class=css::GROUP role="group" aria-label=aria>
        {label.map(|l|view!{<div class=css::GROUP_LABEL>{l}</div>})}
        {children()}
    </div>}
}
#[component]
pub fn ComboboxSearch(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional)] on_input: Option<Callback<String>>,
) -> impl IntoView {
    let store = expect_context::<ComboContext>().store;
    let value = value.unwrap_or_else(|| RwSignal::new(String::new()));
    view! {<input class=join(&[css::SEARCH,c::input::INPUT]) role="searchbox" autocomplete="off" placeholder=opt(placeholder)
    aria-controls=store.list_id() aria-activedescendant=move||store.selected.get()
    prop:value=move||value.get()
    on:keydown=move|e|{store.handle_key(&e,true);}
    on:input=move|e|{
        value.set(event_target_value(&e));store.reset_selected_option();
        if let Some(f)=on_input{f.run(value.get_untracked());}
    }/>}
}

#[component]
pub fn PillsInput(
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] required: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let field = Field {
        name: "PillsInput",
        id: id.unwrap_or_else(|| crate::theme::id("pills")),
        size,
        variant,
        radius,
        required,
        label,
        description,
        error,
        disabled,
        styles: styles.resolve("PillsInput"),
        ..Default::default()
    };
    let input = view! {<div class=field.class("input",c::input::INPUT) style=field.styles.css("input","")
        data-variant=field.variant.clone() data-no-overflow="true"
        data-disabled=move||flag(disabled.get()) data-error=move||flag(!error.with(String::is_empty))>
        <Provider value=field.id.clone()>{children()}</Provider>
    </div>};
    field.wrap(input.into_any(), None, None, true, false)
}
#[component]
pub fn PillsInputField(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] placeholder: String,
    #[prop(default = "visible")] kind: &'static str,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] on_input: Option<Callback<String>>,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(String::new()));
    let id = use_context::<String>();
    view! {<input id=id class=c::pills_input::FIELD data-type=kind placeholder=opt(placeholder)
    disabled=move||disabled.get() prop:value=move||value.get()
    on:input=move|e|{value.set(event_target_value(&e));if let Some(f)=on_input{f.run(value.get_untracked());}}/>}
}

#[derive(Clone, Copy)]
enum Binding {
    Single {
        value: RwSignal<String>,
        change: Option<Callback<String>>,
        auto: bool,
        deselect: bool,
    },
    Multiple {
        value: RwSignal<Vec<String>>,
        change: Option<Callback<Vec<String>>>,
        tags: bool,
        max: usize,
    },
}
impl Binding {
    fn matches(self, key: &str) -> bool {
        match self {
            Self::Single { value, .. } => value.with(|v| v == key),
            Self::Multiple { value, .. } => value.with(|v| v.iter().any(|x| x == key)),
        }
    }
    fn many(self) -> bool {
        matches!(self, Self::Multiple { .. })
    }
    fn auto(self) -> bool {
        matches!(self, Self::Single { auto: true, .. })
    }
    fn tags(self) -> bool {
        matches!(self, Self::Multiple { tags: true, .. })
    }
    fn set_text(self, text: String) {
        if let Self::Single { value, change, .. } = self
            && value.get_untracked() != text
        {
            value.set(text.clone());
            if let Some(f) = change {
                f.run(text);
            }
        }
    }
    fn add_tags(self, text: &str, separators: &[char]) {
        let Self::Multiple {
            value,
            change,
            max,
            tags: true,
        } = self
        else {
            return;
        };
        let mut next = value.get_untracked();
        let mut seen: std::collections::HashSet<_> =
            next.iter().map(|item| item.to_lowercase()).collect();
        let initial_count = next.len();
        for tag in text
            .split(separators)
            .map(str::trim)
            .filter(|t| !t.is_empty())
        {
            if next.len() >= max {
                break;
            }
            if seen.insert(tag.to_lowercase()) {
                next.push(tag.to_owned());
            }
        }
        if next.len() != initial_count {
            value.set(next.clone());
            if let Some(f) = change {
                f.run(next);
            }
        }
    }
    fn update(self, item: Option<String>) {
        match self {
            Self::Single {
                value, deselect, ..
            } => {
                let mut next = item.unwrap_or_default();
                if deselect && next == value.get_untracked() {
                    next.clear();
                }
                self.set_text(next);
            }
            Self::Multiple {
                value, change, max, ..
            } => {
                let mut next = value.get_untracked();
                if let Some(item) = item {
                    if let Some(i) = next.iter().position(|v| v == &item) {
                        next.remove(i);
                    } else if next.len() < max {
                        next.push(item);
                    } else {
                        return;
                    }
                } else {
                    next.clear();
                }
                value.set(next.clone());
                if let Some(f) = change {
                    f.run(next);
                }
            }
        }
    }
    fn empty(self) -> bool {
        match self {
            Self::Single { value, .. } => value.with(String::is_empty),
            Self::Multiple { value, .. } => value.with(Vec::is_empty),
        }
    }
    fn label(self, data: Signal<Vec<Choice>>) -> String {
        if let Self::Single { value, auto, .. } = self {
            let key = value.get();
            if auto {
                return key;
            }
            return data.with(|options| {
                options
                    .iter()
                    .find(|o| o.value == key)
                    .map(|o| o.label.clone())
                    .unwrap_or_default()
            });
        }
        String::new()
    }
    fn hidden(self) -> String {
        match self {
            Self::Single { value, .. } => value.get(),
            Self::Multiple { value, .. } => value.with(|v| v.join(",")),
        }
    }
}
struct Pick {
    data: Signal<Vec<Choice>>,
    binding: Binding,
    field: Field,
    name: String,
    aria_label: String,
    store: ComboboxStore,
    placeholder: String,
    readonly: Signal<bool>,
    searchable: bool,
    clearable: bool,
    clear_label: String,
    position: &'static str,
    max_height: f64,
    check: bool,
    aligned: bool,
    reverse: bool,
    hide_picked: bool,
    limit: usize,
    no_match: String,
    search: Option<RwSignal<String>>,
    search_change: Option<Callback<String>>,
    split: Vec<char>,
    first: bool,
    on_blur: bool,
    left: Option<ViewFnOnce>,
    right: Option<ViewFnOnce>,
    option: Option<Callback<(Choice, bool), AnyView>>,
    filter: Option<Callback<(Choice, String), bool>>,
}
impl Pick {
    fn view(self) -> AnyView {
        let Self {
            data,
            binding,
            mut field,
            name,
            aria_label,
            store,
            placeholder,
            readonly,
            searchable,
            clearable,
            clear_label,
            position,
            max_height,
            check,
            aligned,
            reverse,
            hide_picked,
            limit,
            no_match,
            search,
            search_change,
            split,
            first,
            on_blur,
            left,
            right,
            option,
            filter,
        } = self;
        let many = binding.many();
        let auto = binding.auto();
        let tags = binding.tags();
        let disabled = field.disabled;
        let error = field.error;
        let editable = auto || searchable || tags;
        let locked = move || readonly.get() || disabled.get();
        let target = if many {
            format!("{}-pills", field.id)
        } else {
            field.id.clone()
        };
        store.set_target_id(target.clone());
        let opened = store.opened;
        let input = NodeRef::<leptos::html::Input>::new();
        let single_select = !auto && !many;
        let selected_label = Memo::new(move |_| binding.label(data));
        let search = search.unwrap_or_else(|| RwSignal::new(selected_label.get_untracked()));
        let text = move || {
            if auto || !editable {
                selected_label.get()
            } else {
                search.get()
            }
        };
        let options = Memo::new(move |_| {
            let raw = text();
            let q = if !editable || single_select && selected_label.with(|label| label == &raw) {
                String::new()
            } else {
                raw.trim().to_lowercase()
            };
            let picked_tags = match binding {
                Binding::Multiple {
                    tags: true, value, ..
                } => value.with(|items| {
                    items
                        .iter()
                        .map(|t| t.trim().to_lowercase())
                        .collect::<std::collections::HashSet<_>>()
                }),
                _ => Default::default(),
            };
            data.with(|options| {
                options
                    .iter()
                    .filter(|o| {
                        if (tags && picked_tags.contains(&o.label.trim().to_lowercase()))
                            || (hide_picked && binding.matches(&o.value))
                        {
                            return false;
                        }
                        if let Some(f) = filter {
                            f.run(((*o).clone(), q.clone()))
                        } else {
                            q.is_empty() || o.label.to_lowercase().contains(&q)
                        }
                    })
                    .take(limit)
                    .cloned()
                    .collect::<Vec<_>>()
            })
        });
        let query = move |text: String| {
            search.set(text.clone());
            store.reset_selected_option();
            if let Some(f) = search_change {
                f.run(text);
            }
        };
        if single_select && searchable {
            Effect::watch(
                move || selected_label.get(),
                move |label, _, _| {
                    if search.with_untracked(|current| current != label) {
                        query(label.clone());
                    }
                },
                false,
            );
        }
        let dismiss = move || {
            store.close();
            if !auto {
                query(selected_label.get_untracked());
            }
        };
        let select = move |item: String| {
            if locked() {
                return;
            }
            if tags {
                binding.add_tags(&item, &[]);
            } else {
                binding.update(Some(item));
            }
            if many {
                query(String::new());
            } else {
                dismiss();
            }
            if let Some(el) = input.get_untracked() {
                let _ = el.focus();
            }
        };
        let toggle = move || {
            if locked() {
                return;
            }
            if opened.get_untracked() {
                dismiss();
            } else {
                store.open();
            }
        };
        if single_select {
            Effect::new(move |_| {
                if opened.get() {
                    queue_microtask(move || {
                        if opened.try_get_untracked() == Some(true)
                            && let Some(active) = store
                                .options()
                                .iter()
                                .find(|el| el.has_attribute("data-combobox-active"))
                        {
                            store.active.set_value(Some(active.id()));
                            ComboboxStore::scroll_to(active);
                        }
                    });
                }
            });
        }
        let split = StoredValue::new(split);
        let change = move |e: web_sys::Event| {
            if locked() {
                return;
            }
            let raw = event_target_value(&e);
            if auto {
                binding.set_text(raw.clone());
            }
            query(raw);
            store.open();
            if first {
                queue_microtask(move || {
                    if opened.try_get_untracked() == Some(true) {
                        store.select_option(0);
                    }
                });
            }
        };
        let commit_tags = move |raw: String| {
            split.with_value(|seps| binding.add_tags(&raw, seps));
            query(String::new());
        };
        let paste = move |e: web_sys::ClipboardEvent| {
            if tags
                && !locked()
                && let Some(data) = e.clipboard_data()
            {
                e.prevent_default();
                let mut raw = search.get_untracked();
                raw.push_str(&data.get_data("text/plain").unwrap_or_default());
                commit_tags(raw);
            }
        };
        let key = move |e: KeyboardEvent| {
            if locked() || e.is_composing() {
                return;
            }
            if store.handle_key(&e, editable) {
                return;
            }
            let text = search.get_untracked();
            let key = e.key();
            if tags
                && !text.trim().is_empty()
                && key.chars().count() == 1
                && split.with_value(|seps| key.starts_with(seps.as_slice()))
            {
                e.prevent_default();
                commit_tags(text);
                return;
            }
            match key.as_str() {
                "Enter" if tags && !text.trim().is_empty() => {
                    e.prevent_default();
                    select(text);
                }
                "Backspace" if text.is_empty() || tags && text.trim().is_empty() => {
                    if let Binding::Multiple { value, .. } = binding
                        && let Some(last) = value.with_untracked(|items| items.last().cloned())
                        && (tags
                            || !data.with_untracked(|options| {
                                options.iter().any(|o| o.value == last && o.disabled)
                            }))
                    {
                        e.prevent_default();
                        binding.update(Some(last));
                    }
                }
                _ => {}
            }
        };
        let blurred = move || {
            if tags && !on_blur {
                store.close();
                return;
            }
            if tags && !locked() {
                binding.add_tags(&search.get_untracked(), &[]);
            }
            dismiss();
        };
        let (part, base) = if many {
            ("inputField", c::pills_input::FIELD)
        } else {
            ("input", c::input::INPUT)
        };
        let list = store.list_id();
        let visible_field = editable || !placeholder.is_empty();
        let labelled_by = (!field.label.is_empty()).then(|| format!("{}-label", field.id));
        let list_label = opt(aria_label.clone()).filter(|_| labelled_by.is_none());
        let required = field.required;
        use leptos::attr;
        let aria = (
            attr::role("combobox"),
            attr::aria_label(opt(aria_label)),
            attr::aria_controls(move || opened.get().then(|| list.clone())),
            attr::aria_expanded(move || opened.get().to_string()),
            attr::aria_activedescendant(move || store.selected.get()),
            attr::aria_haspopup("listbox"),
            attr::aria_describedby(field.described()),
            attr::aria_invalid(move || flag(!error.with(String::is_empty))),
        );
        let control = view! {<input type="text" id=field.id.clone() class=field.class(part,base) style=field.styles.css(part,"")
        node_ref=input autocomplete="off" name=auto.then(||name.clone())
        disabled=move||disabled.get() data-disabled=move||flag(disabled.get()) data-error=move||flag(!error.with(String::is_empty))
        data-variant=(!many).then(||field.variant.clone()) data-pointer=flag(many&&!editable)
        inputmode=(!editable).then_some("none") data-type=many.then_some(if visible_field{"visible"}else{"hidden"})
        data-expanded=move||flag(opened.get())
        required=move||required&&binding.empty() readonly=move||!editable||readonly.get()
        placeholder=opt(placeholder) prop:value=text
        on:focus=move|_|if editable&&!locked(){store.open();}
        on:click=move|_|{
            if !many&&!locked(){if editable{store.open();}else{store.focus_target(); toggle();}}
        }
        on:keydown=key on:blur=move|_|blurred() on:input=change on:paste={paste} {..aria}/>};
        let can_clear = move || clearable && !binding.empty() && !locked();
        let size = field.size.clone();
        let control = if let Binding::Multiple { value, .. } = binding {
            let pill_size = size.clone();
            let pill_styles = Styles::default()
                .class("root", field.class("pill", ""))
                .style("root", field.styles.css("pill", ""));
            let clear_padding = match size.as_str() {
                "xs" => "41px",
                "md" => "60px",
                "lg" => "72px",
                "xl" => "89px",
                _ => "50px",
            };
            let pills = move || {
                value.get().into_iter().map(|item| {
                    let choice = if tags { None } else {
                        data.with(|options| options.iter().find(|o| o.value == item).cloned())
                    };
                    let removable = !readonly.get() && !choice.as_ref().is_some_and(|o| o.disabled);
                    let title = choice.map_or_else(|| item.clone(), |o| o.label);
                    if removable {
                        let remove = Callback::new(move |_| {
                            if !locked() {
                                binding.update(Some(item.clone()));
                            }
                        });
                        view! {<Pill size=pill_size.clone() styles=pill_styles.clone() remove_label=format!("Remove {title}") disabled
                            on_remove=remove>{title}</Pill>}.into_any()
                    } else {
                        view! {<Pill size=pill_size.clone() styles=pill_styles.clone() disabled>{title}</Pill>}.into_any()
                    }
                }).collect_view()
            };
            view!{<div id=target class=field.class("input",c::input::INPUT) style=field.styles.css("input","")
                data-variant=field.variant.clone() data-error=move||flag(!error.with(String::is_empty))
                data-disabled=move||flag(disabled.get()) data-no-overflow="true" data-expanded=move||flag(!tags&&opened.get())
                on:click=move|_|{
                    if locked(){return}
                    if let Some(el)=input.get_untracked(){let _=el.focus();}
                    if editable{store.open();}else{toggle();}
                }>
                <div class=field.class("pillsList",c::pill::GROUP) style=field.styles.css("pillsList","")
                    style:padding-inline-end=move||(!tags&&can_clear()).then_some(clear_padding)
                    style:--pg-gap=size_var("pg-gap",&size) data-size=size.clone()>
                    {pills}{control}
                </div>
            </div>}.into_any()
        } else {
            control.into_any()
        };
        let show_arrow = !auto && !tags;
        if show_arrow {
            set(
                field.styles.styles.entry("wrapper".into()).or_default(),
                "--input-right-section-pointer-events",
                "none",
            );
        }
        let right = if let Some(right) = right {
            RightSection::Static(Some(right.run()))
        } else if clearable {
            let clear = Callback::new(move |_| {
                binding.update(None);
                query(String::new());
                if tags {
                    if let Some(el) = input.get_untracked() {
                        let _ = el.focus();
                    }
                    store.open();
                }
            });
            let button_size = size.clone();
            let button = move || view! {<ComboboxClearButton on_clear=clear size=button_size.clone() aria_label=clear_label.clone()/>};
            if show_arrow {
                let arrow_size = size.clone();
                let arrow = move || view! {<ComboboxChevron size=arrow_size.clone() error/>};
                RightSection::Static(Some(
                    view! {
                        <InputClearSection clearable=Signal::derive(can_clear) size=size.clone()
                            clear_section=button default_right_section=arrow/>
                    }
                    .into_any(),
                ))
            } else {
                RightSection::when(can_clear, button)
            }
        } else {
            RightSection::Static(
                show_arrow.then(|| view! {<ComboboxChevron size=size.clone() error/>}.into_any()),
            )
        };
        let input = field.wrap(control, left.map(|v| v.run()), right, many, !editable);
        let mut styles = field.styles;
        for part in [
            "dropdown",
            "options",
            "option",
            "group",
            "groupLabel",
            "empty",
        ] {
            let class = styles.class_names.entry(part.to_owned()).or_default();
            *class = join(&[&format!("mantine-{}-{part}", field.name), class]);
        }
        let floating = ChoiceList {
            store,
            position,
            max_height,
            size,
            styles,
            options: options.into(),
            no_match,
            option,
            check,
            aligned,
            reverse,
            many,
            label: list_label,
            labelled_by,
            select: Callback::new(move |item: Choice| {
                select(if auto { item.label } else { item.value })
            }),
            matches: Callback::new(move |key: String| !auto && !tags && binding.matches(&key)),
        }
        .into_view();
        view!{
            {input}
            {(!auto).then(||view!{<input type="hidden" name=opt(name) value=move||binding.hidden() disabled=move||disabled.get()/>})}
            {floating}
        }.into_any()
    }
}

struct ChoiceList {
    store: ComboboxStore,
    position: &'static str,
    max_height: f64,
    size: String,
    styles: Styles,
    options: Signal<Vec<Choice>>,
    no_match: String,
    option: Option<Callback<(Choice, bool), AnyView>>,
    check: bool,
    aligned: bool,
    reverse: bool,
    many: bool,
    label: Option<String>,
    labelled_by: Option<String>,
    select: Callback<Choice>,
    matches: Callback<String, bool>,
}
impl ChoiceList {
    fn row(&self, item: &Choice) -> AnyView {
        let id = StoredValue::new(id("option"));
        let key = StoredValue::new(item.value.clone());
        let matches = self.matches;
        let picked = move || matches.run(key.get_value());
        let disabled = item.disabled;
        let select = self.select;
        let selected = self.store.selected;
        let reverse = self.reverse;
        let content = if let Some(render) = self.option {
            let item = item.clone();
            (move || render.run((item.clone(), picked()))).into_any()
        } else {
            let aligned = self.aligned;
            let mark = self.check.then_some(move || {
                if picked() {
                    crate::checks::checkmark(
                        css::OPTIONS_DROPDOWN_CHECK_ICON.to_owned(),
                        false.into(),
                    )
                } else if aligned {
                    view! {<div class=css::OPTIONS_DROPDOWN_CHECK_PLACEHOLDER></div>}.into_any()
                } else {
                    ().into_any()
                }
            });
            let label = view! {<span>{item.label.clone()}</span>};
            if reverse {
                (label, mark).into_any()
            } else {
                (mark, label).into_any()
            }
        };
        let item = item.clone();
        view! {
            <div id=id.get_value() class=self.styles.classes("option",&join(&[css::OPTION,css::OPTIONS_DROPDOWN_OPTION]))
                style=self.styles.css("option","") role="option" data-combobox-option="true" data-reverse=flag(reverse)
                data-combobox-selected=move||selected.with(|v|flag(v.as_ref()==Some(&id.get_value())))
                data-combobox-disabled=flag(disabled) aria-disabled=flag(disabled)
                data-combobox-active=move||flag(picked()) data-checked=move||flag(picked()) aria-selected=move||picked().to_string()
                on:click=move|_|if !disabled{select.run(item.clone());}>
                {content}
            </div>
        }.into_any()
    }
    fn rows(&self) -> AnyView {
        self.options.with(|choices| {
            choices.chunk_by(|a, b| a.group == b.group).map(|group| {
                let rows = group.iter().map(|item| self.row(item)).collect_view();
                let Some(label) = &group[0].group else {
                    return rows.into_any();
                };
                let id = id("group");
                view! {
                    <div role="group" aria-labelledby=id.clone() class=self.styles.classes("group",css::GROUP)
                        style=self.styles.css("group","")>
                        <div id=id.clone() class=self.styles.classes("groupLabel",css::GROUP_LABEL)
                            style=self.styles.css("groupLabel","")>{label.clone()}</div>
                        {rows}
                    </div>
                }.into_any()
            }).collect_view().into_any()
        })
    }
    fn into_view(self) -> AnyView {
        let options = self.options;
        let empty = move || options.with(Vec::is_empty);
        let hide_empty = self.no_match.is_empty();
        let height = self.max_height.to_string();
        let list = std::sync::Arc::new(self);
        let config = list.clone();
        dropdown(
            config.store,
            config.position,
            f64::INFINITY,
            &config.size,
            &config.styles,
            Some(Signal::derive(move || hide_empty && empty())),
            move || {
                let rows = list.clone();
                let message = list.no_match.clone();
                let class = list.styles.classes("empty", css::EMPTY);
                let style = list.styles.css("empty", "");
                view! {
                    <div id=list.store.list_id() class=list.styles.classes("options",css::OPTIONS)
                        style=list.styles.css("options",&option_vars(&list.size)) role="listbox" aria-label=list.label.clone()
                        aria-labelledby=list.labelled_by.clone() aria-multiselectable=flag(list.many)>
                        <ScrollAreaAutosize kind="scroll" max_height=height.clone()
                            scrollbar_size="var(--combobox-padding)" offset_scrollbars="y">
                            {move || rows.rows()}
                        </ScrollAreaAutosize>
                        {move || (!hide_empty && empty()).then(|| view! {
                            <div class=class.clone() style=style.clone()>{message.clone()}</div>
                        })}
                    </div>
                }.into_any()
            },
        )
    }
}

#[component]
pub fn OptionsDropdown(
    #[prop(into)] data: Signal<Vec<Choice>>,
    #[prop(optional, into)] value: Signal<Vec<String>>,
    #[prop(optional, into)] search: Signal<String>,
    #[prop(optional)] multiple: bool,
    #[prop(default = true)] with_check_icon: bool,
    #[prop(optional)] align_check_icon: bool,
    #[prop(default = "left")] check_icon_position: &'static str,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] nothing_found_message: String,
    #[prop(optional)] render_option: Option<Callback<(Choice, bool), AnyView>>,
    #[prop(default=usize::MAX)] limit: usize,
    #[prop(optional)] hide_picked_options: bool,
) -> impl IntoView {
    let ctx = expect_context::<ComboContext>();
    let options = Signal::derive(move || {
        let q = search.with(|s| s.trim().to_lowercase());
        data.with(|options| {
            options
                .iter()
                .filter(|item| {
                    (!hide_picked_options || !value.with(|v| v.contains(&item.value)))
                        && (q.is_empty() || item.label.to_lowercase().contains(&q))
                })
                .take(limit)
                .cloned()
                .collect()
        })
    });
    ChoiceList {
        store: ctx.store,
        position: ctx.position,
        max_height: ctx.height,
        size: ctx.size,
        styles: ctx.styles,
        options,
        no_match: nothing_found_message,
        option: render_option,
        check: with_check_icon,
        aligned: align_check_icon,
        reverse: check_icon_position == "right",
        many: multiple,
        label: opt(label),
        labelled_by: None,
        select: Callback::new(move |item: Choice| {
            if let Some(f) = ctx.submit {
                f.run(item.value);
            }
        }),
        matches: Callback::new(move |key| value.with(|v| v.contains(&key))),
    }
    .into_view()
}

#[component]
pub fn ComboboxDropdownTarget(children: Children) -> impl IntoView {
    let store = expect_context::<ComboContext>().store;
    view! {<div id=store.target_id()>{children()}</div>}
}
pub use ComboboxDropdownTarget as ComboboxPopoverTarget;
pub use ComboboxDropdownTargetProps as ComboboxPopoverTargetProps;

#[component]
pub fn ComboboxEventsTarget(
    #[prop(optional)] editable: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let store = expect_context::<ComboContext>().store;
    let node = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        let Some(el) = node.get().and_then(|n| n.first_element_child()) else {
            return;
        };
        let _ = el.set_attribute("role", "combobox");
        let _ = el.set_attribute(
            "aria-expanded",
            if store.opened.get() { "true" } else { "false" },
        );
        let _ = el.set_attribute("aria-controls", &store.list_id());
        let _ = el.set_attribute("aria-haspopup", "listbox");
        if let Some(id) = store.selected.get() {
            let _ = el.set_attribute("aria-activedescendant", &id);
        } else {
            let _ = el.remove_attribute("aria-activedescendant");
        }
    });
    view! {<div node_ref=node style="display:contents" on:keydown=move|e:KeyboardEvent|{
        if !disabled.get_untracked()&&!e.default_prevented(){store.handle_key(&e,editable);}
    }>{children()}</div>}
}

#[component]
pub fn ComboboxClearButton(
    on_clear: Callback<()>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="Clear".into(),into)] aria_label: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    view! {<crate::InputClearButton on_clear size aria_label styles attr:tabindex="-1"/>}
}

#[component]
pub fn ComboboxHiddenInput(
    #[prop(into)] name: String,
    #[prop(into)] value: Signal<Vec<String>>,
    #[prop(default=",".into(),into)] values_divider: String,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {<input type="hidden" name=name value=move||value.with(|v|v.join(&values_divider)) disabled=move||disabled.get()/>}
}

macro_rules! picker {
    ($component:ident,$v:ty,$make:expr) => {
        #[component]
        pub fn $component(
            #[prop(optional, into)] data: Signal<Vec<Choice>>,
            #[prop(optional)] value: Option<RwSignal<$v>>,
            #[prop(optional, into)] default_value: $v,
            #[prop(optional)] on_change: Option<Callback<$v>>,
            #[prop(optional)] search_value: Option<RwSignal<String>>,
            #[prop(optional)] on_search_change: Option<Callback<String>>,
            #[prop(optional)] dropdown_opened: Option<RwSignal<bool>>,
            #[prop(optional)] on_dropdown_change: Option<Callback<bool>>,
            #[prop(default = "bottom")] position: &'static str,
            #[prop(optional, into)] id: Option<String>,
            #[prop(optional, into)] name: String,
            #[prop(optional, into)] label: String,
            #[prop(optional, into)] description: String,
            #[prop(optional, into)] error: Signal<String>,
            #[prop(optional, into)] success: Signal<String>,
            #[prop(optional, into)] aria_label: String,
            #[prop(optional, into)] placeholder: String,
            #[prop(default="sm".into(),into)] size: String,
            #[prop(default="default".into(),into)] variant: String,
            #[prop(optional, into)] radius: String,
            #[prop(optional)] required: bool,
            #[prop(optional, into)] disabled: Signal<bool>,
            #[prop(optional, into)] readonly: Signal<bool>,
            #[prop(optional)] searchable: bool,
            #[prop(default = true)] allow_deselect: bool,
            #[prop(optional)] clearable: bool,
            #[prop(default="Clear".into(),into)] clear_label: String,
            #[prop(default = 220.)] max_dropdown_height: f64,
            #[prop(default = true)] with_check_icon: bool,
            #[prop(optional)] with_aligned_labels: bool,
            #[prop(optional)] check_icon_right: bool,
            #[prop(optional)] hide_picked_options: bool,
            #[prop(default=usize::MAX)] max_values: usize,
            #[prop(default=usize::MAX)] limit: usize,
            #[prop(optional, into)] nothing_found_message: String,
            #[prop(default=vec![','])] split_chars: Vec<char>,
            #[prop(default = true)] accept_value_on_blur: bool,
            #[prop(optional)] select_first_option_on_change: bool,
            #[prop(optional, into)] left_section: Option<ViewFnOnce>,
            #[prop(optional, into)] right_section: Option<ViewFnOnce>,
            #[prop(optional)] render_option: Option<Callback<(Choice, bool), AnyView>>,
            #[prop(optional)] filter: Option<Callback<(Choice, String), bool>>,
            #[prop(optional)] styles: Styles,
        ) -> impl IntoView {
            let value = value.unwrap_or_else(|| RwSignal::new(default_value));
            let binding: Binding = ($make)(value, on_change, max_values, allow_deselect);
            let kind = stringify!($component);
            let field = Field {
                name: kind,
                id: id.unwrap_or_else(|| crate::theme::id(kind)),
                size,
                variant,
                radius,
                label,
                description,
                error,
                success,
                required,
                disabled,
                styles: styles.resolve(kind),
            };
            let mut store = ComboboxStore::new();
            if let Some(open) = dropdown_opened {
                store.opened = open;
            }
            store.change = on_dropdown_change;
            Pick {
                data,
                binding,
                field,
                name,
                aria_label,
                store,
                placeholder,
                readonly,
                searchable,
                clearable,
                clear_label,
                position,
                max_height: max_dropdown_height,
                check: with_check_icon && !binding.auto() && !binding.tags(),
                aligned: with_aligned_labels,
                reverse: check_icon_right,
                hide_picked: hide_picked_options,
                limit,
                no_match: nothing_found_message,
                search: search_value,
                search_change: on_search_change,
                split: split_chars,
                first: select_first_option_on_change,
                on_blur: accept_value_on_blur,
                left: left_section,
                right: right_section,
                option: render_option,
                filter,
            }
            .view()
        }
    };
}
picker!(Select, String, |value, change, _, deselect| {
    Binding::Single {
        value,
        change,
        deselect,
        auto: false,
    }
});
picker!(Autocomplete, String, |value, change, _, _| {
    Binding::Single {
        value,
        change,
        deselect: false,
        auto: true,
    }
});
picker!(MultiSelect, Vec<String>, |value, change, max, _| {
    Binding::Multiple {
        value,
        change,
        max,
        tags: false,
    }
});
picker!(TagsInput, Vec<String>, |value, change, max, _| {
    Binding::Multiple {
        value,
        change,
        max,
        tags: true,
    }
});
