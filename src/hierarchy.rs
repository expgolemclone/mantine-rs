use crate::{
    AccordionChevron, CloseButton, ComboboxChevron, Pill, TreeController, TreeNode,
    classes::{self as c, cascader as ca, combobox as cb, tree_select as ts},
    combobox::{ComboboxStore, dropdown},
    input::Field,
    theme::*,
};
use leptos::prelude::*;
use std::collections::BTreeSet;
use web_sys::KeyboardEvent;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlatTreeNode {
    pub value: String,
    pub label: String,
    pub level: usize,
    pub path: Vec<String>,
    pub labels: Vec<String>,
    pub leaf: bool,
    pub disabled: bool,
    pub last: bool,
}
impl FlatTreeNode {
    pub fn flatten<T>(nodes: &[TreeNode<T>], disabled: &[String]) -> Vec<Self> {
        fn walk<T>(
            nodes: &[TreeNode<T>],
            disabled: &[String],
            path: &mut Vec<String>,
            labels: &mut Vec<String>,
            out: &mut Vec<FlatTreeNode>,
        ) {
            for (i, node) in nodes.iter().enumerate() {
                path.push(node.value.clone());
                labels.push(node.label.clone());
                out.push(FlatTreeNode {
                    value: node.value.clone(),
                    label: node.label.clone(),
                    level: path.len(),
                    path: path.clone(),
                    labels: labels.clone(),
                    leaf: !node.has_children(),
                    disabled: disabled.contains(&node.value),
                    last: i + 1 == nodes.len(),
                });
                walk(&node.children, disabled, path, labels, out);
                path.pop();
                labels.pop();
            }
        }
        let mut out = vec![];
        walk(nodes, disabled, &mut vec![], &mut vec![], &mut out);
        out
    }
}

#[derive(Clone, Copy)]
enum PickMode {
    Single {
        value: RwSignal<String>,
        on_change: Option<Callback<String>>,
    },
    Multiple {
        values: RwSignal<Vec<String>>,
        on_change: Option<Callback<Vec<String>>>,
        check: bool,
        strategy: &'static str,
        max: usize,
    },
    Path {
        value: RwSignal<Vec<String>>,
        on_change: Option<Callback<Vec<String>>>,
        path: RwSignal<Vec<String>>,
        change_on_select: bool,
        close_on_select: bool,
    },
}
#[derive(Clone, Copy)]
struct Browser {
    mode: PickMode,
    flat: StoredValue<Vec<FlatTreeNode>>,
    store: ComboboxStore,
    tree: TreeController,
    query: RwSignal<String>,
    deselect: bool,
    expand_on_click: bool,
    on_expanded_change: Option<Callback<Vec<String>>>,
    clear_search: bool,
    separator: StoredValue<String>,
}
impl Browser {
    fn index(self, key: &str) -> Option<usize> {
        self.flat
            .with_value(|items| items.iter().position(|n| n.value == key))
    }
    fn id(self, index: usize) -> String {
        format!("{}-{index}", self.store.list_id())
    }
    fn focused(self) -> Option<usize> {
        self.store
            .selected
            .get_untracked()?
            .rsplit_once('-')?
            .1
            .parse()
            .ok()
    }
    fn item(self, index: usize) -> FlatTreeNode {
        self.flat.with_value(|items| items[index].clone())
    }
    fn expanded(self, index: usize) -> bool {
        self.flat.with_value(|items| {
            self.tree
                .expanded
                .with(|keys| keys.contains(&items[index].value))
        })
    }
    fn toggle(self, index: usize) {
        let item = self.item(index);
        if item.leaf || item.disabled {
            return;
        }
        self.tree.toggle_expanded(&item.value);
        if let Some(f) = self.on_expanded_change {
            f.run(self.tree.expanded.get_untracked().into_iter().collect());
        }
    }
    fn active(self, i: usize) -> bool {
        self.flat.with_value(|items| {
            let item = &items[i];
            match self.mode {
                PickMode::Single { value, .. } => value.with(|s| *s == item.value),
                PickMode::Multiple { values, check, .. } => {
                    if check {
                        self.tree.is_checked(&item.value)
                    } else {
                        values.with(|s| s.contains(&item.value))
                    }
                }
                PickMode::Path { value, .. } => value.with(|s| *s == item.path),
            }
        })
    }
    fn text(self, hidden: bool) -> String {
        match self.mode {
            PickMode::Single { value, .. } => {
                let key = value.get();
                if hidden {
                    key
                } else {
                    self.index(&key)
                        .map(|i| self.item(i).label)
                        .unwrap_or_default()
                }
            }
            PickMode::Multiple { values, .. } => values.with(|v| v.join(",")),
            PickMode::Path { value, .. } => value.with(|path| {
                if hidden {
                    return path.join(",");
                }
                self.flat.with_value(|items| {
                    items
                        .iter()
                        .find(|item| item.path == *path)
                        .map(|n| n.labels.join(&self.separator.get_value()))
                        .unwrap_or_default()
                })
            }),
        }
    }
    fn close(self) {
        self.store.close();
        self.query.set(String::new());
    }
    fn clear(self) {
        match self.mode {
            PickMode::Single { value, on_change } => {
                value.set(String::new());
                if let Some(cb) = on_change {
                    cb.run(String::new());
                }
            }
            PickMode::Multiple {
                values: value,
                on_change,
                ..
            }
            | PickMode::Path {
                value, on_change, ..
            } => {
                value.set(Vec::new());
                self.tree.uncheck_all();
                if let Some(cb) = on_change {
                    cb.run(Vec::new());
                }
            }
        }
        self.close();
    }
    fn choose(self, i: usize) {
        let item = self.item(i);
        if item.disabled {
            return;
        }
        if self.expand_on_click && !item.leaf {
            self.toggle(i);
        }
        match self.mode {
            PickMode::Single { value, on_change } => {
                let next = if self.deselect && value.get_untracked() == item.value {
                    String::new()
                } else {
                    item.value
                };
                value.set(next.clone());
                if let Some(cb) = on_change {
                    cb.run(next);
                }
                self.close();
            }
            PickMode::Multiple {
                values,
                on_change,
                check,
                strategy,
                max,
            } => {
                let mut next = values.get_untracked();
                if check {
                    let previous = self.tree.checked.get_untracked();
                    if untrack(|| self.tree.is_checked(&item.value)) {
                        self.tree.uncheck(&item.value);
                    } else {
                        self.tree.check(&item.value);
                    }
                    next = untrack(|| {
                        self.flat.with_value(|items| {
                            items
                                .iter()
                                .filter(|node| {
                                    if !self.tree.is_checked(&node.value) {
                                        return false;
                                    }
                                    if self.tree.check_strictly {
                                        return true;
                                    }
                                    match strategy {
                                        "all" => true,
                                        "parent" => !node.path[..node.level - 1]
                                            .iter()
                                            .any(|p| self.tree.is_checked(p)),
                                        _ => node.leaf,
                                    }
                                })
                                .map(|n| n.value.clone())
                                .collect()
                        })
                    });
                    if next.len() > max {
                        self.tree.checked.set(previous);
                        return;
                    }
                } else if next.contains(&item.value) {
                    next.retain(|v| v != &item.value);
                } else if next.len() < max {
                    next.push(item.value);
                } else {
                    return;
                }
                values.set(next.clone());
                if let Some(cb) = on_change {
                    cb.run(next);
                }
                if self.clear_search {
                    self.query.set(String::new());
                }
            }
            PickMode::Path {
                value,
                on_change,
                path,
                change_on_select,
                close_on_select,
            } => {
                path.set(item.path.clone());
                if !item.leaf && !change_on_select {
                    return;
                }
                let next = if self.deselect && value.get_untracked() == item.path {
                    vec![]
                } else {
                    item.path
                };
                value.set(next.clone());
                if let Some(cb) = on_change {
                    cb.run(next);
                }
                if close_on_select || item.leaf {
                    self.close();
                }
            }
        }
    }
    fn key(self, e: &KeyboardEvent, searchable: bool) {
        let key = e.key();
        if !e.is_composing()
            && self.store.opened.get_untracked()
            && self.query.with_untracked(String::is_empty)
            && matches!(key.as_str(), "ArrowRight" | "ArrowLeft")
        {
            let forward = key == "ArrowRight";
            if let Some(i) = self.focused() {
                let item = self.item(i);
                match self.mode {
                    PickMode::Path { path, .. } => {
                        if forward && !item.leaf {
                            path.set(item.path);
                            self.store.selected.set(Some(self.id(i + 1)));
                        } else if !forward && item.level > 1 {
                            let parent = item.path[..item.level - 1].to_vec();
                            if let Some(idx) = self
                                .flat
                                .with_value(|items| items.iter().position(|n| n.path == parent))
                            {
                                self.store.selected.set(Some(self.id(idx)));
                            }
                            path.set(parent);
                        }
                    }
                    _ => {
                        if !item.leaf && untrack(|| self.expanded(i)) != forward {
                            self.toggle(i);
                        } else if forward && !item.leaf {
                            self.store.select_next_option();
                        } else if !forward
                            && item.level > 1
                            && let Some(idx) = self.index(&item.path[item.level - 2])
                        {
                            self.store.selected.set(Some(self.id(idx)));
                        }
                    }
                }
                e.prevent_default();
                return;
            }
        }
        if key == "Backspace"
            && self.query.with_untracked(String::is_empty)
            && let PickMode::Multiple { values, .. } = self.mode
            && let Some(key) = values.with_untracked(|v| v.last().cloned())
            && let Some(i) = self.index(&key)
        {
            e.prevent_default();
            self.choose(i);
            return;
        }
        if self.store.handle_key(e, searchable) && key == "Escape" {
            self.query.set(String::new());
        }
    }
}

#[component]
pub fn TreeSelectOption(
    node: FlatTreeNode,
    #[prop(optional, into)] expanded: Signal<bool>,
    #[prop(optional, into)] active: Signal<bool>,
    #[prop(optional, into)] indeterminate: Signal<bool>,
    #[prop(optional)] checkbox: bool,
    #[prop(default = true)] with_lines: bool,
    #[prop(optional)] on_toggle: Option<Callback<()>>,
    #[prop(optional)] on_select: Option<Callback<()>>,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] render_node: Option<Callback<FlatTreeNode, AnyView>>,
) -> impl IntoView {
    let disabled = node.disabled;
    let level = node.level.max(1);
    let has = !node.leaf;
    let text = if let Some(cb) = render_node {
        cb.run(node)
    } else {
        node.label.into_any()
    };
    let lead = if has {
        view!{<span role="button" class=ts::EXPAND_ICON aria-label=move||if expanded.get(){"Collapse"}else{"Expand"}
            data-expanded=move||flag(expanded.get()) on:click=move|e|{e.stop_propagation();if let Some(f)=on_toggle{f.run(());}}>
            <AccordionChevron/>
        </span>}.into_any()
    } else {
        view! {<span class=ts::EXPAND_ICON></span>}.into_any()
    };
    let lines = if with_lines {
        (0..level.saturating_sub(1)).map(|i|view!{<span class=ts::GUIDE_LINE aria-hidden="true"
        style:inset-inline-start=format!("calc(var(--ts-option-padding-x) + ({} + 0.5) * var(--ts-level-offset))",i)></span>}).collect_view()
    } else {
        vec![]
    };
    let checked = move || {
        checkbox.then(|| {
            if indeterminate.get() {
                "mixed"
            } else if active.get() {
                "true"
            } else {
                "false"
            }
        })
    };
    view!{<div class=styles.classes("option",&join(&[cb::OPTION,ts::OPTION])) style=styles.css("option",&format!("padding-inline-start:calc(var(--ts-option-padding-x) + {} * var(--ts-level-offset))",level-1))
        role="option" data-combobox-option="" aria-selected=move||active.get().to_string()
        aria-checked=checked aria-expanded=move||has.then(||expanded.get().to_string())
        data-combobox-active=move||flag(active.get()) aria-disabled=flag(disabled) data-combobox-disabled=flag(disabled)
        on:click=move|_|if !disabled&&let Some(f)=on_select{f.run(());}>
        {lines}{lead}
        {checkbox.then(||view!{<input type="checkbox" tabindex="-1" aria-hidden="true" style="pointer-events:none" prop:checked=move||active.get() prop:indeterminate=move||indeterminate.get()/>})}
        <span class=ts::LABEL>{text}</span>
        {move||(!checkbox&&active.get()).then(||crate::checks::checkmark(ts::CHECK_ICON.to_owned(),false.into()))}
    </div>}.attr("aria-level",level)
}

#[derive(Clone)]
struct Options {
    browser: Browser,
    styles: Styles,
    render: Option<Callback<FlatTreeNode, AnyView>>,
    with_lines: bool,
    nothing: String,
    hover: bool,
    columns: bool,
    max_levels: usize,
    column_width: String,
}
impl Options {
    fn tree(&self) -> AnyView {
        let b = self.browser;
        let query = b.query.get().trim().to_lowercase();
        let check = matches!(b.mode, PickMode::Multiple { check: true, .. });
        let indices = b.flat.with_value(|items| {
            let expanded = b.tree.expanded.get();
            let matches = items
                .iter()
                .filter(|n| n.label.to_lowercase().contains(&query))
                .flat_map(|n| n.path.iter().cloned())
                .collect::<BTreeSet<_>>();
            items
                .iter()
                .enumerate()
                .filter_map(|(i, n)| {
                    let view = if query.is_empty() {
                        n.path[..n.level - 1].iter().all(|p| expanded.contains(p))
                    } else {
                        matches.contains(&n.value)
                    };
                    view.then_some(i)
                })
                .collect::<Vec<_>>()
        });
        if indices.is_empty() {
            return self.empty();
        }
        indices.into_iter().map(|i|{
            let id=b.id(i);
            let active=Signal::derive(move||b.active(i));
            let expanded=Signal::derive(move||b.expanded(i));
            let indeterminate=Signal::derive(move||b.flat.with_value(|items|b.tree.is_indeterminate(&items[i].value)));
            let styles=self.styles.clone();
            let render=self.render;
            view!{<TreeSelectOption node=b.item(i) active expanded indeterminate checkbox=check with_lines=self.with_lines styles
                on_toggle=Callback::new(move|_|b.toggle(i)) on_select=Callback::new(move|_|b.choose(i))
                render_node=Callback::new(move|node:FlatTreeNode|if let Some(cb)=render{cb.run(node)}else{node.label.into_any()})
                attr:id=id attr:data-combobox-selected=move||flag(b.store.selected.get()==Some(b.id(i)))/>}
        }).collect_view().into_any()
    }
    fn empty(&self) -> AnyView {
        view! {<div class=cb::EMPTY>{self.nothing.clone()}</div>}.into_any()
    }
    fn path(&self) -> AnyView {
        let b = self.browser;
        let PickMode::Path {
            path,
            change_on_select,
            ..
        } = b.mode
        else {
            return ().into_any();
        };
        let query = b.query.get().trim().to_lowercase();
        let current = path.get();
        let rows = b.flat.get_value();
        let columns = self.columns && query.is_empty();
        let last = if columns {
            (current.len() + 1)
                .min(
                    rows.iter()
                        .filter(|n| n.path.starts_with(&current))
                        .map(|n| n.level)
                        .max()
                        .unwrap_or(current.len()),
                )
                .max(1)
        } else {
            1
        };
        let first = last.saturating_sub(self.max_levels.max(1)) + 1;
        let mut any = false;
        let levels=(first..=last).map(|level|{
            let options=rows.iter().enumerate().filter(|(_,n)|{
                if columns{n.level==level&&n.path[..level-1]==current[..level-1]}
                else{(n.leaf||change_on_select)&&n.labels.join(" ").to_lowercase().contains(&query)}
            }).map(|(i,n)|{
                any=true;
                let open=self.hover&&!n.leaf&&columns;
                let disabled=n.disabled;
                let label=if let Some(f)=self.render{f.run(n.clone())}else if columns{n.label.clone().into_any()}else{n.labels.join(&b.separator.get_value()).into_any()};
                let in_path=current.starts_with(&n.path);
                let show=move||b.store.selected.get()==Some(b.id(i));
                let class=if columns{ca::COLUMN_OPTION.to_owned()}else{join(&[cb::OPTION,ca::FLAT_OPTION])};
                view!{<div role="option" id=b.id(i) class=self.styles.classes("columnOption",&class) data-combobox-option=""
                    aria-disabled=flag(disabled) data-combobox-disabled=flag(disabled) data-disabled=flag(disabled)
                    data-active=move||flag(show()) data-combobox-selected=move||flag(show()) data-in-path=flag(in_path)
                    aria-selected=move||b.active(i).to_string() data-selected=move||flag(b.active(i))
                    on:click=move|_|b.choose(i) on:pointerenter=move|_|if !disabled&&open&&path.get_untracked()!=b.item(i).path{path.set(b.item(i).path);}>
                    <span class=ca::COLUMN_OPTION_LABEL>{label}</span>
                    {move||b.active(i).then(||crate::checks::checkmark(ca::COLUMN_OPTION_CHECK.into(),false.into()))}
                    {(columns&&!n.leaf).then(||view!{<span class=ca::COLUMN_OPTION_ICON><AccordionChevron/></span>})}
                </div>}
            }).collect_view();
            if columns{view!{<div class=ca::COLUMN data-last=flag(level==last)><div class=ca::COLUMN_SCROLL role="listbox">{options}</div></div>}.into_any()}else{options.into_any()}
        }).collect_view();
        if !any {
            return self.empty();
        }
        if !columns {
            return levels.into_any();
        }
        let width = length(&self.column_width);
        view!{<div class=ca::COLUMNS_LIST style:--cascader-column-width=width role="presentation">{levels}</div>}.into_any()
    }

    fn view(self, mut field: Field, config: InputConfig) -> AnyView {
        let b = self.browser;
        let store = b.store;
        let InputConfig {
            searchable,
            placeholder,
            readonly,
            clearable,
            name,
            position,
            height,
            open_on_focus,
        } = config;
        let disabled = field.disabled;
        let error = field.error;
        let locked = move || disabled.get_untracked() || readonly.get_untracked();
        let multi = matches!(b.mode, PickMode::Multiple { .. });
        let cascade = matches!(b.mode, PickMode::Path { .. });
        store.set_target_id(format!("{}-wrapper", field.id));
        let opened = store.opened;
        let query = b.query;
        let open = move || {
            if locked() {
                return;
            }
            if !opened.get_untracked()
                && let PickMode::Path { value, path, .. } = b.mode
            {
                path.set(value.get_untracked());
            }
            store.open();
        };
        let size = field.size.clone();
        let input = NodeRef::<leptos::html::Input>::new();
        let text = move || {
            if searchable && opened.get() {
                query.get()
            } else if multi {
                String::new()
            } else {
                b.text(false)
            }
        };
        let (part, base) = if multi {
            ("inputField", c::pills_input::FIELD)
        } else {
            ("input", c::input::INPUT)
        };
        let control = view! {
            <input id=field.id.clone() node_ref=input role="combobox" class=field.class(part,base) style=field.styles.css(part,"")
                data-variant=field.variant.clone() aria-invalid=move||flag(!error.with(String::is_empty))
                data-error=move||flag(!error.with(String::is_empty))
                autocomplete="off" inputmode=(!searchable).then_some("none") aria-haspopup="listbox"
                aria-controls=store.list_id() aria-expanded=move||opened.get().to_string() aria-activedescendant=move||store.selected.get()
                aria-describedby=field.described() aria-required=flag(field.required) disabled=move||disabled.get()
                readonly=move||!searchable||readonly.get() placeholder=move||(!multi||b.text(true).is_empty()).then(||placeholder.clone())
                prop:value=text data-expanded=move||flag(opened.get())
                on:input=move|e|{query.set(event_target_value(&e));store.reset_selected_option();open();}
                on:blur=move|_|b.close() on:focus=move|_|if searchable&&open_on_focus{open();}
                on:click=move|_|if !multi{if !searchable&&opened.get_untracked(){b.close();}else{open();}}
                on:keydown=move|e|if !locked(){b.key(&e,searchable);}/>
        };
        let control = if let PickMode::Multiple { values, .. } = b.mode {
            let pills = move || {
                values.get().into_iter().filter_map(|key|{
                let i=b.index(&key)?;
                Some(view!{<Pill disabled on_remove=Callback::new(move|_|if !locked(){b.choose(i);})>{b.item(i).label}</Pill>})
            }).collect_view()
            };
            view!{<div class=field.class("input",c::input::INPUT) style=field.styles.css("input","") data-variant=field.variant.clone()
                data-no-overflow="true" data-disabled=move||flag(disabled.get()) data-error=move||flag(!error.with(String::is_empty))
                on:click=move|_|{if let Some(el)=input.get_untracked(){let _=el.focus();}open();}>
                <div class=field.class("pillsList",c::pill::GROUP) style=field.styles.css("pillsList","") style:--pg-gap=size_var("pg-gap",&size)>{pills}{control}</div></div>}.into_any()
        } else {
            control.into_any()
        };
        if !clearable {
            set(
                field.styles.styles.entry("wrapper".into()).or_default(),
                "--input-right-section-pointer-events",
                "none",
            );
        }
        let arrow_size = size.clone();
        let right=(move||if clearable&&!b.text(true).is_empty()&&!disabled.get()&&!readonly.get(){
            view!{<CloseButton attr:aria-label="Clear" on:mousedown=move|ev|ev.prevent_default() on:click=move|_|b.clear()/>}.into_any()
        }else{view!{<ComboboxChevron size=arrow_size.clone() error/>}.into_any()}).into_any();
        let control = field.wrap(control, None, Some(right), multi, !searchable);
        let class = join(&[cb::OPTIONS, if cascade { "" } else { ts::OPTIONS_WRAPPER }]);
        let label = field.label.clone();
        let styles = field.styles;
        if cascade {
            store.set_dropdown_width("max-content");
        }
        let popup = dropdown(store, position, height, &size, &styles, None, move || {
            let options = self.clone();
            view!{<div class=class.clone() id=store.list_id() role="listbox" aria-label=opt(label.clone()) aria-multiselectable=flag(multi)>
                {move||if cascade{options.path()}else{options.tree()}}
            </div>}.into_any()
        });
        view!{{control}{popup}<input type="hidden" name=opt(name) disabled=move||disabled.get() value=move||b.text(true)/>}.into_any()
    }
}
struct InputConfig {
    searchable: bool,
    placeholder: String,
    readonly: Signal<bool>,
    clearable: bool,
    name: String,
    position: &'static str,
    height: f64,
    open_on_focus: bool,
}

#[component]
pub fn TreeSelect(
    data: Vec<TreeNode>,
    #[prop(optional)] disabled_values: Vec<String>,
    #[prop(optional)] allow_deselect: Option<bool>,
    #[prop(optional)] clearable: bool,
    #[prop(optional)] searchable: bool,
    #[prop(default = true)] open_on_focus: bool,
    #[prop(optional)] search_value: Option<RwSignal<String>>,
    #[prop(optional)] store: ComboboxStore,
    #[prop(optional)] render_node: Option<Callback<FlatTreeNode, AnyView>>,
    #[prop(default="Nothing found".into(),into)] nothing_found_message: String,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional)] required: bool,
    #[prop(optional)] styles: Styles,
    #[prop(default = "single")] mode: &'static str,
    #[prop(default = "bottom")] position: &'static str,
    #[prop(default = 250.)] max_dropdown_height: f64,
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional)] values: Option<RwSignal<Vec<String>>>,
    #[prop(optional)] default_values: Vec<String>,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] on_values_change: Option<Callback<Vec<String>>>,
    #[prop(optional)] expanded_values: Option<RwSignal<BTreeSet<String>>>,
    #[prop(optional)] default_expand_all: bool,
    #[prop(optional)] default_expanded_values: Vec<String>,
    #[prop(optional)] on_expanded_change: Option<Callback<Vec<String>>>,
    #[prop(optional)] expand_on_click: bool,
    #[prop(default = true)] with_lines: bool,
    #[prop(default = true)] clear_search_on_change: bool,
    #[prop(default = "child")] checked_strategy: &'static str,
    #[prop(optional)] check_strictly: bool,
    #[prop(default=usize::MAX)] max_values: usize,
) -> impl IntoView {
    let mut tree = TreeController::new();
    tree.check_strictly = check_strictly;
    tree.initialize(&data);
    if let Some(expanded) = expanded_values {
        tree.expanded = expanded;
    } else if default_expand_all {
        tree.expand_all();
    } else {
        tree.expanded
            .set(default_expanded_values.into_iter().collect());
    }
    let mode = if matches!(mode, "multiple" | "checkbox") {
        let check = mode == "checkbox";
        let values = values.unwrap_or_else(|| RwSignal::new(default_values));
        if check {
            Effect::new(move |_| {
                let values = values.get();
                batch(move || {
                    tree.uncheck_all();
                    for key in values {
                        tree.check(&key);
                    }
                });
            });
        }
        PickMode::Multiple {
            values,
            on_change: on_values_change,
            check,
            strategy: checked_strategy,
            max: max_values,
        }
    } else {
        PickMode::Single {
            value: value.unwrap_or_else(|| RwSignal::new(default_value)),
            on_change,
        }
    };
    let browser = Browser {
        mode,
        flat: StoredValue::new(FlatTreeNode::flatten(&data, &disabled_values)),
        tree,
        store,
        query: search_value.unwrap_or_default(),
        deselect: allow_deselect.unwrap_or(true),
        expand_on_click,
        on_expanded_change,
        clear_search: clear_search_on_change,
        separator: StoredValue::new(String::new()),
    };
    let field = Field {
        name: "TreeSelect",
        id: id.unwrap_or_else(|| crate::theme::id("choice")),
        label,
        description,
        error,
        required,
        disabled,
        variant,
        radius,
        size,
        styles: styles.resolve("TreeSelect"),
        ..Default::default()
    };
    let config = InputConfig {
        searchable,
        placeholder,
        readonly,
        clearable,
        name,
        position,
        height: max_dropdown_height,
        open_on_focus,
    };
    Options {
        browser,
        styles: field.styles.clone(),
        render: render_node,
        with_lines,
        nothing: nothing_found_message,
        hover: false,
        columns: false,
        max_levels: 0,
        column_width: String::new(),
    }
    .view(field, config)
}

#[component]
pub fn Cascader(
    data: Vec<TreeNode>,
    #[prop(optional)] disabled_values: Vec<String>,
    #[prop(optional)] allow_deselect: Option<bool>,
    #[prop(optional)] clearable: bool,
    #[prop(optional)] searchable: bool,
    #[prop(default = true)] open_on_focus: bool,
    #[prop(optional)] search_value: Option<RwSignal<String>>,
    #[prop(optional)] store: ComboboxStore,
    #[prop(optional)] render_node: Option<Callback<FlatTreeNode, AnyView>>,
    #[prop(default="Nothing found".into(),into)] nothing_found_message: String,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional)] required: bool,
    #[prop(optional)] styles: Styles,
    #[prop(default = "bottom-start")] position: &'static str,
    #[prop(default = 260.)] max_dropdown_height: f64,
    #[prop(optional)] value: Option<RwSignal<Vec<String>>>,
    #[prop(optional)] default_value: Vec<String>,
    #[prop(optional)] on_change: Option<Callback<Vec<String>>>,
    #[prop(optional)] change_on_select: bool,
    #[prop(optional)] close_on_select: Option<bool>,
    #[prop(default = "click")] expand_trigger: &'static str,
    #[prop(default = true)] with_columns: bool,
    #[prop(default="/".into(),into)] separator: String,
    #[prop(default = 3)] max_displayed_levels: usize,
    #[prop(default="200".into(),into)] column_width: String,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let mode = PickMode::Path {
        value,
        on_change,
        path: RwSignal::new(value.get_untracked()),
        change_on_select,
        close_on_select: close_on_select.unwrap_or(!change_on_select),
    };
    let browser = Browser {
        mode,
        flat: StoredValue::new(FlatTreeNode::flatten(&data, &disabled_values)),
        tree: TreeController::new(),
        store,
        query: search_value.unwrap_or_default(),
        deselect: allow_deselect.unwrap_or(true),
        expand_on_click: false,
        on_expanded_change: None,
        clear_search: true,
        separator: StoredValue::new(format!(" {separator} ")),
    };
    let field = Field {
        name: "Cascader",
        id: id.unwrap_or_else(|| crate::theme::id("choice")),
        label,
        description,
        error,
        required,
        disabled,
        variant,
        radius,
        size,
        styles: styles.resolve("Cascader"),
        ..Default::default()
    };
    let config = InputConfig {
        searchable,
        placeholder,
        readonly,
        clearable,
        name,
        position,
        height: max_dropdown_height,
        open_on_focus,
    };
    Options {
        browser,
        styles: field.styles.clone(),
        render: render_node,
        with_lines: false,
        nothing: nothing_found_message,
        hover: expand_trigger == "hover",
        columns: with_columns,
        max_levels: max_displayed_levels,
        column_width,
    }
    .view(field, config)
}
