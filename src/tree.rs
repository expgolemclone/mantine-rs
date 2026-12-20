use crate::{Loader, classes::tree as css, theme::*};
use leptos::prelude::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    future::Future,
    pin::Pin,
};
use wasm_bindgen::JsCast;
use web_sys::{DragEvent, HtmlElement, KeyboardEvent};

/// Unique values are independent of display labels. Extra payload stays in Rust.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeNode<T = ()> {
    pub value: String,
    pub label: String,
    pub data: T,
    pub children: Vec<Self>,
    pub lazy: bool,
    pub kind: Option<String>,
}

impl TreeNode<()> {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self::with_data(value, label, ())
    }
}

impl<T> TreeNode<T> {
    pub fn with_data(value: impl Into<String>, label: impl Into<String>, data: T) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            data,
            children: vec![],
            lazy: false,
            kind: None,
        }
    }
    pub fn branch(mut self, children: Vec<Self>) -> Self {
        self.children = children;
        self
    }
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = Some(kind.into());
        self
    }
    pub fn has_children(&self) -> bool {
        self.lazy || !self.children.is_empty()
    }

    /// Expand only ancestors, never select other leaves or change display order.
    pub fn ancestors(data: &[Self], matches: impl Fn(&T) -> bool) -> BTreeSet<String> {
        fn walk<T>(
            nodes: &[TreeNode<T>],
            matches: &impl Fn(&T) -> bool,
            out: &mut BTreeSet<String>,
        ) -> bool {
            let mut found = false;
            for node in nodes {
                let child = walk(&node.children, matches, out);
                if child {
                    out.insert(node.value.clone());
                }
                found |= child || matches(&node.data);
            }
            found
        }
        let mut out = BTreeSet::new();
        walk(data, &matches, &mut out);
        out
    }
}

type Keys = BTreeSet<String>;

#[derive(Default)]
struct Index {
    order: Vec<String>,
    descendants: BTreeMap<String, Keys>,
}
impl Index {
    fn visit<T>(&mut self, nodes: &[TreeNode<T>]) -> Keys {
        let mut keys = Keys::new();
        for node in nodes {
            self.order.push(node.value.clone());
            if node.children.is_empty() {
                keys.insert(node.value.clone());
            } else {
                let leaves = self.visit(&node.children);
                keys.extend(leaves.iter().cloned());
                self.descendants.insert(node.value.clone(), leaves);
            }
        }
        keys
    }
    fn between(&self, from: &str, to: &str) -> Keys {
        let index = |v| self.order.iter().position(|x| x == v);
        match (index(from), index(to)) {
            (Some(a), Some(b)) => self.order[a.min(b)..=a.max(b)].iter().cloned().collect(),
            _ => Keys::new(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TreeController {
    pub expanded: RwSignal<Keys>,
    pub selected: RwSignal<Keys>,
    pub checked: RwSignal<Keys>,
    pub multiple: bool,
    pub check_strictly: bool,
    anchor: StoredValue<Option<String>>,
    index: StoredValue<Index>,
}

impl Default for TreeController {
    fn default() -> Self {
        Self {
            expanded: RwSignal::default(),
            selected: RwSignal::default(),
            checked: RwSignal::default(),
            multiple: false,
            check_strictly: false,
            anchor: StoredValue::new(None),
            index: StoredValue::new(Index::default()),
        }
    }
}

impl TreeController {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn initialize<T>(self, data: &[TreeNode<T>]) {
        let mut index = Index::default();
        index.visit(data);
        self.index.set_value(index);
        if !self.check_strictly {
            let normalized = self
                .checked
                .with_untracked(|s| s.iter().flat_map(|key| self.check_targets(key)).collect());
            self.checked.set(normalized);
        }
    }
    pub fn expand(self, key: &str) {
        self.expanded.update(|s| {
            s.insert(key.into());
        });
    }
    pub fn collapse(self, key: &str) {
        self.expanded.update(|s| {
            s.remove(key);
        });
    }
    pub fn toggle_expanded(self, key: &str) {
        if self.expanded.with_untracked(|s| s.contains(key)) {
            self.collapse(key);
        } else {
            self.expand(key);
        }
    }
    pub fn expand_all(self) {
        self.expanded
            .set(self.index.with_value(|i| i.order.iter().cloned().collect()));
    }
    pub fn collapse_all(self) {
        self.expanded.set(Keys::new());
    }
    pub fn select(self, key: &str) {
        self.anchor.set_value(Some(key.into()));
        self.selected.update(|s| {
            if !self.multiple {
                s.clear();
            }
            s.insert(key.into());
        });
    }
    pub fn deselect(self, key: &str) {
        if self.anchor.with_value(|v| v.as_deref() == Some(key)) {
            self.anchor.set_value(None);
        }
        self.selected.update(|s| {
            s.remove(key);
        });
    }
    pub fn toggle_selected(self, key: &str) {
        if self.selected.with_untracked(|s| s.contains(key)) {
            self.deselect(key);
        } else {
            self.select(key);
        }
    }
    pub fn clear_selected(self) {
        self.anchor.set_value(None);
        self.selected.set(Keys::new());
    }
    pub fn select_range(self, key: &str) {
        if let Some(start) = self.anchor.get_value() {
            self.selected
                .set(self.index.with_value(|i| i.between(&start, key)));
        } else {
            self.select(key);
        }
    }
    fn check_targets(self, key: &str) -> Keys {
        if !self.check_strictly
            && let Some(leaves) = self.index.with_value(|i| i.descendants.get(key).cloned())
        {
            return leaves;
        }
        Keys::from([key.to_string()])
    }
    pub fn check(self, key: &str) {
        self.checked.update(|s| s.extend(self.check_targets(key)));
    }
    pub fn uncheck(self, key: &str) {
        let keys = self.check_targets(key);
        self.checked.update(|s| s.retain(|k| !keys.contains(k)));
    }
    pub fn check_all(self) {
        self.checked.set(self.index.with_value(|i| {
            i.order
                .iter()
                .filter(|v| self.check_strictly || !i.descendants.contains_key(*v))
                .cloned()
                .collect()
        }));
    }
    pub fn uncheck_all(self) {
        self.checked.set(Keys::new());
    }
    pub fn is_checked(self, key: &str) -> bool {
        self.checked.with(|s| self.check_targets(key).is_subset(s))
    }
    pub fn is_indeterminate(self, key: &str) -> bool {
        let keys = self.check_targets(key);
        self.checked
            .with(|s| !keys.is_disjoint(s) && !keys.is_subset(s))
    }
}

#[derive(Clone)]
pub struct TreeItem<T: 'static = ()> {
    pub value: String,
    pub label: String,
    pub data: T,
    pub level: usize,
    pub expanded: Memo<bool>,
    pub selected: Memo<bool>,
    pub has_children: bool,
    pub controller: TreeController,
    pub loading: RwSignal<bool>,
    pub error: RwSignal<Option<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropPosition {
    Before,
    Inside,
    After,
}

#[derive(Clone, Debug)]
pub struct TreeDrop {
    pub dragged: String,
    pub target: String,
    pub position: DropPosition,
}

pub type TreeLoad<T> = Pin<Box<dyn Future<Output = Result<Vec<TreeNode<T>>, String>>>>;

struct Options<T: 'static> {
    controller: TreeController,
    styles: StoredValue<Styles>,
    render_node: Option<Callback<TreeItem<T>, AnyView>>,
    on_activate: Option<Callback<TreeItem<T>>>,
    on_expand: Option<Callback<HtmlElement>>,
    on_collapse: Option<Callback<String>>,
    on_load_children: Option<Callback<String, TreeLoad<T>>>,
    on_drag_drop: Option<Callback<TreeDrop>>,
    allow_drop: Option<Callback<TreeDrop, bool>>,
    dragged: StoredValue<Option<HtmlElement>, LocalStorage>,
    expand_on_click: bool,
    expand_on_space: bool,
    check_on_space: bool,
    select_on_click: bool,
    allow_range_selection: bool,
    keep_mounted: bool,
    tab: RwSignal<String>,
}
impl<T> Copy for Options<T> {}
impl<T> Clone for Options<T> {
    fn clone(&self) -> Self {
        *self
    }
}

fn move_focus(current: &HtmlElement, key: &str) -> Option<HtmlElement> {
    let root = current.closest("[role=tree]").ok()??;
    let nodes = root.query_selector_all("[role=treeitem]").ok()?;
    let list = (0..nodes.length())
        .filter_map(|i| nodes.get(i)?.dyn_into::<HtmlElement>().ok())
        .filter(|n| n.closest("[hidden]").ok().flatten().is_none())
        .collect::<Vec<_>>();
    let index = list.iter().position(|n| n == current)?;
    let next = match key {
        "Home" => list.first(),
        "End" => list.last(),
        "ArrowDown" | "ArrowRight" => list.get(index + 1),
        "ArrowUp" => index.checked_sub(1).and_then(|i| list.get(i)),
        "ArrowLeft" => list[..index]
            .iter()
            .rev()
            .find(|n| n.contains(Some(current))),
        _ => None,
    }?;
    let _ = next.set_attribute("data-focus-ring", "true");
    let _ = next.focus();
    Some(next.clone())
}

fn drop_target(
    node: &HtmlElement,
    dragged: &HtmlElement,
    ev: &DragEvent,
    branch: bool,
) -> Option<TreeDrop> {
    if dragged.contains(Some(node)) {
        return None;
    }
    let rect = node.first_element_child()?.get_bounding_client_rect();
    let ratio = (ev.client_y() as f64 - rect.top()) / rect.height();
    let position = if branch && (0.25..0.75).contains(&ratio) {
        DropPosition::Inside
    } else if ratio < 0.5 {
        DropPosition::Before
    } else {
        DropPosition::After
    };
    Some(TreeDrop {
        dragged: dragged.get_attribute("data-value")?,
        target: node.get_attribute("data-value")?,
        position,
    })
}

impl<T: Clone + Send + Sync + 'static> Options<T> {
    fn draw(self, nodes: Vec<TreeNode<T>>, level: usize) -> AnyView {
        nodes
            .into_iter()
            .map(|node| self.item(node, level))
            .collect_view()
            .into_any()
    }

    fn item(self, node: TreeNode<T>, level: usize) -> impl IntoView {
        let branch = node.has_children();
        let controller = self.controller;
        let key = StoredValue::new(node.value.clone());
        let selected = Memo::new(move |_| {
            controller
                .selected
                .with(|s| key.with_value(|k| s.contains(k)))
        });
        let expanded = Memo::new(move |_| {
            branch
                && controller
                    .expanded
                    .with(|s| key.with_value(|k| s.contains(k)))
        });
        let loading = RwSignal::new(false);
        let error = RwSignal::new(None);
        let item = StoredValue::new(TreeItem {
            data: node.data,
            label: node.label.clone(),
            value: node.value.clone(),
            level,
            expanded,
            selected,
            controller,
            has_children: branch,
            loading,
            error,
        });
        let reference = NodeRef::<leptos::html::Li>::new();
        let focus = move || self.tab.set(key.get_value());
        let toggle = move || {
            if !branch {
                return;
            }
            let value = key.get_value();
            if expanded.get_untracked() {
                controller.collapse(&value);
                if let Some(f) = self.on_collapse {
                    f.run(value);
                }
            } else {
                controller.expand(&value);
                if let Some(f) = self.on_expand
                    && let Some(el) = reference.get_untracked()
                {
                    queue_microtask(move || f.run(el.unchecked_into()));
                }
            }
        };
        let activate = move |range: bool| {
            if range && self.allow_range_selection && controller.multiple {
                controller.select_range(&key.get_value());
            } else {
                if self.expand_on_click {
                    toggle();
                }
                if self.select_on_click {
                    controller.select(&key.get_value());
                }
                if let Some(f) = self.on_activate {
                    f.run(item.get_value());
                }
            }
        };
        let keyboard = move |e: KeyboardEvent| {
            if e.is_composing() || e.alt_key() || e.meta_key() || e.ctrl_key() {
                return;
            }
            let Some(el) = reference.get_untracked() else {
                return;
            };
            if e.target().is_none_or(|t| {
                t.as_ref() as &wasm_bindgen::JsValue != el.as_ref() as &wasm_bindgen::JsValue
            }) {
                return;
            }
            let raw = e.key();
            let rtl = el.matches(":dir(rtl)").unwrap_or(false);
            let action = match (rtl, raw.as_str()) {
                (true, "ArrowLeft") => "ArrowRight",
                (true, "ArrowRight") => "ArrowLeft",
                (_, k) => k,
            };
            match action {
                "Enter" => activate(e.shift_key()),
                " " => {
                    if self.check_on_space {
                        let k = key.get_value();
                        if untrack(|| controller.is_checked(&k)) {
                            controller.uncheck(&k);
                        } else {
                            controller.check(&k);
                        }
                    }
                    if self.expand_on_space {
                        if branch {
                            toggle();
                        } else if !self.check_on_space {
                            activate(e.shift_key());
                        }
                    }
                }
                "ArrowRight" if !branch => return,
                "ArrowRight" if !expanded.get_untracked() => toggle(),
                "ArrowLeft" if expanded.get_untracked() => toggle(),
                "Home" | "End" | "ArrowRight" | "ArrowLeft" | "ArrowDown" | "ArrowUp" => {
                    if let Some(n) = move_focus(&el, action)
                        && self.allow_range_selection
                        && controller.multiple
                        && e.shift_key()
                        && let Some(value) = n.get_attribute("data-value")
                    {
                        controller.select_range(&value);
                    }
                }
                _ => return,
            }
            e.stop_propagation();
            e.prevent_default();
        };
        let class = |part: &str, base: &str| self.styles.with_value(|s| s.classes(part, base));
        let style = |part: &str, base: &str| self.styles.with_value(|s| s.css(part, base));
        let label = if let Some(render) = self.render_node {
            render.run(item.get_value())
        } else {
            node.label.clone().into_any()
        };
        let children=branch.then(||{
            let nodes=RwSignal::new(node.children);
            if node.lazy && let Some(load)=self.on_load_children{
                let loaded=StoredValue::new(false);
                Effect::new(move |_|{
                    if !expanded.get() || loaded.get_value() || loading.get_untracked(){return}
                    loading.set(true);
                    error.set(None);
                    let future=load.run(key.get_value());
                    leptos::task::spawn_local(async move{
                        let result=future.await;
                        if nodes.is_disposed(){return}
                        match result{
                            Ok(children)=>{
                                loaded.set_value(true);
                                controller.index.update_value(|index|{
                                    let leaves=index.visit(&children);
                                    index.descendants.insert(key.get_value(),leaves);
                                });
                                nodes.set(children);
                            },
                            Err(message)=>error.set(Some(message))
                        }
                        loading.set(false);
                    });
                });
            }
            let sub=class("subtree",css::SUBTREE);
            let sub_css=style("subtree","");
            let mounted=Memo::new(move |_|self.keep_mounted||expanded.get());
            move||mounted.get().then(||{
                let entries=self.draw(nodes.get(),level+1);
                view!{<ul role="group" class=sub.clone() style=sub_css.clone() data-level=level hidden=move||!expanded.get()>
                    {move||loading.get().then(||view!{<li role="presentation" class=css::NODE><Loader size="16"/></li>})}
                    {entries}
                </ul>}
            })
        });
        let drag_over = RwSignal::new(None::<&'static str>);
        let drag_target = move |e: &DragEvent| {
            let el = reference.get_untracked()?;
            let dragged = self.dragged.get_value()?;
            let event = drop_target(&el, &dragged, e, branch)?;
            self.allow_drop
                .is_none_or(|f| f.run(event.clone()))
                .then_some(event)
        };
        let active = move || flag(selected.get());
        let label_value = node.value.clone();
        view!{
            <li node_ref=reference class=class("node",css::NODE) role="treeitem" aria-label=node.label
                style=style("node",&format!("--label-offset:calc(var(--level-offset) * {})",level-1))
                data-value=node.value data-level=level data-kind=node.kind data-selected=active
                aria-selected=move||selected.get().to_string()
                aria-expanded=move||branch.then(||expanded.get().to_string())
                tabindex=move||if self.tab.with(|k|key.with_value(|v|v==k)){0}else{-1}
                on:focus=move|_|focus()
                on:blur=move|_|if let Some(n)=reference.get_untracked(){let _=n.remove_attribute("data-focus-ring");}
                on:keydown=keyboard>
                <div class=class("label",css::LABEL) style=style("label","") data-selected=active
                    data-value=label_value
                    on:click=move|ev|{
                        ev.stop_propagation();
                        if let Some(n)=reference.get_untracked(){let _=n.focus();}
                        activate(ev.shift_key());
                    }
                    draggable=flag(self.on_drag_drop.is_some())
                    data-drag-over=move||drag_over.get()
                    on:dragstart=move|e:DragEvent|{
                        if let Some(transfer)=e.data_transfer(){let _=transfer.set_data("text/plain",&key.get_value());}
                        self.dragged.set_value(reference.get_untracked().map(JsCast::unchecked_into));
                        let _=event_target::<HtmlElement>(&e).set_attribute("data-dragging","true");
                    }
                    on:dragend=move|e:DragEvent|{
                        let _=event_target::<HtmlElement>(&e).remove_attribute("data-dragging");
                        self.dragged.set_value(None);
                        drag_over.set(None);
                    }
                    on:dragover=move|e:DragEvent|{
                        if let Some(event)=drag_target(&e){
                            e.prevent_default();
                            drag_over.set(Some(match event.position{DropPosition::After=>"after",DropPosition::Before=>"before",DropPosition::Inside=>"inside"}));
                        }else{drag_over.set(None);}
                    }
                    on:dragleave=move|_|drag_over.set(None)
                    on:drop=move|e:DragEvent|{
                        drag_over.set(None);
                        if let Some(f)=self.on_drag_drop && let Some(event)=drag_target(&e){e.prevent_default();f.run(event);}
                    }>{label}</div>
                {children}
            </li>
        }.attr("aria-level",level)
    }
}

#[component]
pub fn Tree<T: Clone + Send + Sync + 'static>(
    data: Vec<TreeNode<T>>,
    #[prop(optional)] controller: TreeController,
    #[prop(optional)] render_node: Option<Callback<TreeItem<T>, AnyView>>,
    #[prop(optional)] on_activate: Option<Callback<TreeItem<T>>>,
    #[prop(optional)] on_expand: Option<Callback<HtmlElement>>,
    #[prop(optional)] on_collapse: Option<Callback<String>>,
    #[prop(optional)] on_load_children: Option<Callback<String, TreeLoad<T>>>,
    #[prop(optional)] on_drag_drop: Option<Callback<TreeDrop>>,
    #[prop(optional)] allow_drop: Option<Callback<TreeDrop, bool>>,
    #[prop(optional)] styles: Styles,
    #[prop(optional, into)] level_offset: String,
    #[prop(optional)] with_lines: bool,
    #[prop(default = true)] expand_on_click: bool,
    #[prop(default = true)] expand_on_space: bool,
    #[prop(optional)] check_on_space: bool,
    #[prop(optional)] select_on_click: bool,
    #[prop(default = true)] allow_range_selection: bool,
    #[prop(optional)] keep_mounted: bool,
    #[prop(optional, into)] initial_focus: Option<String>,
) -> impl IntoView {
    controller.initialize(&data);
    let styles = styles.resolve("Tree");
    let mut css_vars = String::new();
    set(&mut css_vars, "--level-offset", &spacing(&level_offset));
    let root_class = styles.classes("root", css::ROOT);
    let root_style = styles.css("root", &css_vars);
    let tab = RwSignal::new(
        initial_focus
            .or_else(|| data.first().map(|n| n.value.clone()))
            .unwrap_or_default(),
    );
    let options = Options {
        controller,
        styles: StoredValue::new(styles),
        render_node,
        on_activate,
        on_expand,
        on_collapse,
        on_load_children,
        on_drag_drop,
        allow_drop,
        dragged: StoredValue::new_local(None),
        expand_on_click,
        expand_on_space,
        check_on_space,
        select_on_click,
        allow_range_selection,
        keep_mounted,
        tab,
    };
    let items = options.draw(data, 1);
    view! {<ul role="tree" class=root_class style=root_style aria-multiselectable=controller.multiple.to_string()
    data-tree-root="true" data-with-lines=flag(with_lines)>{items}</ul>}
}
