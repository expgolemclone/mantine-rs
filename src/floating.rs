use crate::{
    classes::{menu, menubar, popover, tooltip, unstyled_button},
    dom,
    theme::*,
};
use gloo_events::{EventListener, EventListenerOptions};
use leptos::{context::Provider, prelude::*};
use std::{rc::Rc, time::Duration};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, KeyboardEvent};

pub use leptos::portal::{Portal, PortalProps};

const FOCUSABLE: &str = "a[href],button:not(:disabled),input:not(:disabled):not([type=hidden]),textarea:not(:disabled),select:not(:disabled),[tabindex]:not([tabindex='-1']),[contenteditable=true]";

fn focusables(root: &Element) -> Vec<HtmlElement> {
    let nodes = root.query_selector_all(FOCUSABLE).unwrap();
    (0..nodes.length())
        .filter_map(|i| nodes.item(i)?.dyn_into::<HtmlElement>().ok())
        .filter(|e| {
            e.tab_index() >= 0
                && e.offset_width() > 0
                && e.offset_height() > 0
                && e.closest("[inert],[hidden]").ok().flatten().is_none()
        })
        .collect()
}
fn focus_first(root: &Element) {
    if let Ok(Some(node)) = root.query_selector("[data-autofocus],[autofocus]") {
        dom::focus(&node);
    } else if let Some(el) = focusables(root).first() {
        dom::focus(el);
    } else if let Ok(Some(item)) = root.query_selector("[role^=menuitem]:not(:disabled)") {
        dom::focus(&item);
    } else {
        dom::focus(root);
    }
}
fn trap_key(e: &KeyboardEvent, root: &Element) {
    if e.key() != "Tab" || e.default_prevented() {
        return;
    }
    let nodes = focusables(root);
    let index = document()
        .active_element()
        .and_then(|el| nodes.iter().position(|n| n.as_ref() as &Element == &el));
    if nodes.is_empty() {
        e.prevent_default();
        return;
    }
    if e.shift_key() && (index.is_none() || index == Some(0)) {
        e.prevent_default();
        dom::focus(nodes.last().unwrap());
    } else if !e.shift_key() && (index.is_none() || index == Some(nodes.len() - 1)) {
        e.prevent_default();
        dom::focus(&nodes[0]);
    }
}

#[component]
pub fn FocusTrap(
    #[prop(default=true.into(),into)] active: Signal<bool>,
    #[prop(default = true)] return_focus: bool,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        let Some(root) = node.get().filter(|_| active.get()) else {
            return;
        };
        let original = document().active_element();
        focus_first(&root);
        if return_focus {
            let original = StoredValue::new_local(original);
            on_cleanup(move || {
                if let Some(Some(el)) = original.try_get_value() {
                    dom::focus(&el);
                }
            });
        }
        let listener = EventListener::new_with_options(
            &document(),
            "keydown",
            EventListenerOptions::enable_prevent_default(),
            move |event| {
                trap_key(event.unchecked_ref(), &root);
            },
        );
        StoredValue::new_local(listener);
    });
    view! {<div node_ref=node style="display:contents">{children()}</div>}
}

#[component]
pub fn FocusTrapInitialFocus() -> impl IntoView {
    view! {<span tabindex="-1" aria-hidden="true" data-autofocus="true" style="position:absolute;width:1px;height:1px;overflow:hidden"></span>}
}

#[component]
pub fn OptionalPortal(
    #[prop(default = true)] within_portal: bool,
    #[prop(optional)] target: Option<String>,
    children: ChildrenFn,
) -> impl IntoView {
    if !within_portal {
        return children();
    }
    if let Some(mount) = target.and_then(|s| document().query_selector(&s).ok().flatten()) {
        view! {<Portal mount=mount>{children()}</Portal>}.into_any()
    } else {
        view! {<Portal>{children()}</Portal>}.into_any()
    }
}

pub(crate) fn transition_state(
    mounted: Signal<bool>,
    duration: u32,
    exit_duration: u32,
    [on_enter, on_entered, on_exit, on_exited]: [Option<Callback<()>>; 4],
) -> (RwSignal<bool>, RwSignal<bool>) {
    let present = RwSignal::new(mounted.get_untracked());
    let active = RwSignal::new(present.get_untracked());
    let reduced = use_theme().respect_reduced_motion;
    Effect::new(move |prev: Option<bool>| {
        let show = mounted.get();
        if prev.is_none_or(|v| v == show) {
            return show;
        }
        let ms = if reduced
            && window()
                .match_media("(prefers-reduced-motion: reduce)")
                .unwrap()
                .is_some_and(|q| q.matches())
        {
            0
        } else if show {
            duration
        } else {
            exit_duration
        };
        if let Some(f) = if show { on_enter } else { on_exit } {
            f.run(());
        }
        if show {
            present.set(true);
            if ms == 0 {
                active.set(true);
            } else {
                request_animation_frame(move || {
                    if mounted.try_get_untracked() == Some(true) {
                        active.try_set(true);
                    }
                });
            }
        } else {
            active.set(false);
        }
        let finish = move || {
            if !show {
                present.set(false);
            }
            if let Some(f) = if show { on_entered } else { on_exited } {
                f.run(());
            }
        };
        if ms == 0 {
            finish();
        } else if let Ok(handle) = set_timeout_with_handle(finish, Duration::from_millis(ms.into()))
        {
            on_cleanup(move || handle.clear());
        }
        show
    });
    (present, active)
}

#[component]
pub fn Transition(
    #[prop(into)] mounted: Signal<bool>,
    #[prop(default = "fade")] transition: &'static str,
    #[prop(default = 250)] duration: u32,
    #[prop(optional)] exit_duration: Option<u32>,
    #[prop(default="ease".into(),into)] timing_function: String,
    #[prop(optional)] keep_mounted: bool,
    #[prop(optional)] on_enter: Option<Callback<()>>,
    #[prop(optional)] on_entered: Option<Callback<()>>,
    #[prop(optional)] on_exit: Option<Callback<()>>,
    #[prop(optional)] on_exited: Option<Callback<()>>,
    #[prop(optional)] styles: Styles,
    children: ChildrenFn,
) -> impl IntoView {
    let exit_duration = exit_duration.unwrap_or(duration);
    let (present, active) = transition_state(
        mounted,
        duration,
        exit_duration,
        [on_enter, on_entered, on_exit, on_exited],
    );
    let (from, origin) = match transition {
        "scale" => ("scale(0)", "center"),
        "scale-x" => ("scaleX(0)", "center"),
        "scale-y" => ("scaleY(0)", "center"),
        "fade-up" => ("translateY(30px)", "center"),
        "fade-down" => ("translateY(-30px)", "center"),
        "fade-left" => ("translateX(30px)", "center"),
        "fade-right" => ("translateX(-30px)", "center"),
        "slide-up" => ("translateY(100%)", "center"),
        "slide-down" => ("translateY(-100%)", "center"),
        "slide-left" => ("translateX(100%)", "center"),
        "slide-right" => ("translateX(-100%)", "center"),
        "pop" => ("scale(.9) translateY(10px)", "center"),
        "pop-top-left" => ("scale(.9) translateY(10px)", "top left"),
        "pop-top-right" => ("scale(.9) translateY(10px)", "top right"),
        "pop-bottom-left" => ("scale(.9) translateY(-10px)", "bottom left"),
        "pop-bottom-right" => ("scale(.9) translateY(-10px)", "bottom right"),
        "rotate-left" => ("translateY(20px) rotate(-5deg)", "bottom"),
        "rotate-right" => ("translateY(20px) rotate(5deg)", "bottom"),
        "skew-up" => ("translateY(20px) skew(-10deg,-5deg)", "bottom"),
        "skew-down" => ("translateY(-20px) skew(-10deg,-5deg)", "top"),
        _ => ("none", "center"),
    };
    let style=styles.css("root",&format!("transition-property:transform,opacity;transition-timing-function:{timing_function};transform-origin:{origin}"));
    move || {
        (present.get()||keep_mounted).then(||view!{
        <div class=styles.classes("root","") data-reduce-motion="true" style=style.clone() inert=move||!mounted.get()
            style:display=move||(!present.get()).then_some("none")
            style:transition-duration=move||format!("{}ms",if mounted.get(){duration}else{exit_duration})
            style:opacity=move||if active.get(){"1"}else{"0"} style:transform=move||if active.get(){"none"}else{from}>
            {children()}
        </div>
    })
    }
}

#[derive(Clone)]
pub(crate) struct Floating {
    pub anchor: String,
    pub position: &'static str,
    pub offset: f64,
    pub width: String,
    pub max_height: f64,
    pub arrow: f64,
    pub close_outside: bool,
    pub escape: bool,
    pub trap_focus: bool,
    pub return_focus: bool,
}
impl Floating {
    pub(crate) fn at(anchor: impl Into<String>, position: &'static str) -> Self {
        Self {
            anchor: anchor.into(),
            position,
            offset: 5.,
            width: "target".into(),
            max_height: 250.,
            arrow: 0.,
            close_outside: true,
            escape: true,
            trap_focus: false,
            return_focus: false,
        }
    }
    fn place(&self, anchor: &Element, panel: &HtmlElement) {
        let rect = anchor.get_bounding_client_rect();
        let doc = document().document_element().unwrap();
        let (vw, vh) = (
            f64::from(doc.client_width()),
            f64::from(doc.client_height()),
        );
        let style = panel.style();
        let set = |key: &str, value: &str| {
            let _ = style.set_property(key, value);
        };
        let width = if self.width == "target" {
            format!("{}px", rect.width())
        } else if self.width.is_empty() {
            "max-content".into()
        } else {
            length(&self.width)
        };
        set("width", &width);
        set("max-width", &format!("{}px", (vw - 10.).max(0.)));
        let (preferred, align) = self
            .position
            .split_once('-')
            .unwrap_or((self.position, "center"));
        let offset = self.offset + self.arrow / 2.;
        let space=|side:&str|match side{
            "left"=>rect.left(),"right"=>vw-rect.right(),"top"=>rect.top(),_=>vh-rect.bottom()
        }-offset-5.;
        let opposite = match preferred {
            "top" => "bottom",
            "left" => "right",
            "right" => "left",
            _ => "top",
        };
        let vertical = matches!(preferred, "top" | "bottom");
        let required = if vertical {
            f64::from(panel.scroll_height() + 2).min(self.max_height)
        } else {
            f64::from(panel.scroll_width() + 2)
        };
        let side = if space(preferred) < required && space(opposite) > space(preferred) {
            opposite
        } else {
            preferred
        };
        let available = (if vertical { space(side) } else { vh - 10. })
            .min(self.max_height)
            .max(0.);
        set("max-height", &format!("{available}px"));
        let bounds = panel.get_bounding_client_rect();
        let (w, h) = (bounds.width(), bounds.height());
        let rtl = dom::rtl(anchor);
        let align = match (vertical && rtl, align) {
            (true, "start") => "end",
            (true, "end") => "start",
            _ => align,
        };
        let cross = |a: f64, b: f64, n: f64| match align {
            "start" => a,
            "end" => b - n,
            _ => (a + b - n) / 2.,
        };
        let x = match side {
            "left" => rect.left() - offset - w,
            "right" => rect.right() + offset,
            _ => cross(rect.left(), rect.right(), w),
        };
        let y = match side {
            "top" => rect.top() - offset - h,
            "bottom" => rect.bottom() + offset,
            _ => cross(rect.top(), rect.bottom(), h),
        };
        let x = x.clamp(5., (vw - w - 5.).max(5.));
        let y = y.clamp(5., (vh - h - 5.).max(5.));
        set("left", &format!("{x}px"));
        set("top", &format!("{y}px"));
        let _ = panel.set_attribute("data-position", side);
        if let Ok(Some(arrow)) = panel.query_selector(":scope > [data-floating-arrow]") {
            let n = self.arrow;
            let (left, top) = if vertical {
                (
                    ((rect.left() + rect.right() - n) / 2. - x).clamp(3., (w - n - 3.).max(3.)),
                    if side == "top" {
                        h - n / 2. - 1.
                    } else {
                        -n / 2. - 1.
                    },
                )
            } else {
                (
                    if side == "left" {
                        w - n / 2. - 1.
                    } else {
                        -n / 2. - 1.
                    },
                    ((rect.top() + rect.bottom() - n) / 2. - y).clamp(3., (h - n - 3.).max(3.)),
                )
            };
            let angle = match side {
                "top" => 225,
                "bottom" => 45,
                "left" => 135,
                _ => 315,
            };
            let _=arrow.set_attribute("style",&format!("position:absolute;width:{n}px;height:{n}px;left:{left}px;top:{top}px;transform:rotate({angle}deg);border-right:0;border-bottom:0;pointer-events:none"));
        }
    }
    pub(crate) fn attach(
        self,
        node: NodeRef<leptos::html::Div>,
        opened: Signal<bool>,
        dismiss: Callback<()>,
    ) {
        Effect::new(move |_| {
            if !opened.get() {
                return;
            }
            let Some(panel) = node.get() else {
                return;
            };
            let Some(anchor) = document().get_element_by_id(&self.anchor) else {
                return;
            };
            if !panel.is_connected() {
                return;
            }
            let _ = panel.show_popover();
            let panel = panel.unchecked_into::<HtmlElement>();
            let config = self.clone();
            let (a, b) = (anchor.clone(), panel.clone());
            let place = Rc::new(move || config.place(&a, &b));
            place();
            let refresh = place.clone();
            dom::observe(&[&anchor, &panel], move || refresh());
            let refresh = place.clone();
            StoredValue::new_local(EventListener::new_with_options(
                &document(),
                "scroll",
                EventListenerOptions::run_in_capture_phase(),
                move |_| refresh(),
            ));
            StoredValue::new_local(EventListener::new(&window(), "resize", move |_| place()));
            if self.trap_focus {
                focus_first(&panel);
            }
            if self.close_outside {
                let (a, b) = (anchor.clone(), panel.clone());
                StoredValue::new_local(EventListener::new_with_options(
                    &document(),
                    "pointerdown",
                    EventListenerOptions::run_in_capture_phase(),
                    move |e| {
                        if let Some(t) = e.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                            && !a.contains(Some(&t))
                            && !b.contains(Some(&t))
                        {
                            dismiss.run(());
                        }
                    },
                ));
            }
            let (trap, escape, restore) = (self.trap_focus, self.escape, self.return_focus);
            let (a, b) = (anchor.clone(), panel.clone());
            StoredValue::new_local(EventListener::new_with_options(
                &document(),
                "keydown",
                EventListenerOptions::enable_prevent_default(),
                move |event| {
                    let e = event.unchecked_ref::<KeyboardEvent>();
                    if e.default_prevented() {
                        return;
                    }
                    if e.key() == "Escape"
                        && b.query_selector("[popover]:popover-open")
                            .ok()
                            .flatten()
                            .is_some()
                    {
                        return;
                    }
                    if e.key() == "Escape" && escape && !e.is_composing() {
                        e.prevent_default();
                        dismiss.run(());
                        if restore {
                            focus_first(&a);
                        }
                    } else if trap {
                        trap_key(e, &b);
                    }
                },
            ));
            let panel = StoredValue::new_local(panel);
            on_cleanup(move || {
                if let Some(node) = panel.try_get_value() {
                    let _ = node.hide_popover();
                }
            });
        });
    }
}

pub(crate) const FLOAT_CSS: &str = "position:fixed;margin:0;inset:auto;overflow:auto;overscroll-behavior:contain;color:inherit;max-width:calc(100vw - 10px);";

#[derive(Clone, Copy)]
struct DelayGroup {
    name: &'static str,
    open: u64,
    close: u64,
    current: StoredValue<Option<RwSignal<bool>>>,
    time: StoredValue<f64>,
}
fn group(name: &'static str) -> Option<DelayGroup> {
    use_context::<DelayGroup>().filter(|g| g.name == name)
}
macro_rules! hover_group {
    ($name:ident,$kind:literal,$open:expr,$close:expr) => {
        #[component]
        pub fn $name(
            #[prop(default=$open)] open_delay: u64,
            #[prop(default=$close)] close_delay: u64,
            children: Children,
        ) -> impl IntoView {
            let ctx = DelayGroup {
                name: $kind,
                open: open_delay,
                close: close_delay,
                current: StoredValue::new(None),
                time: StoredValue::new(0.),
            };
            view! {<Provider value=ctx>{children()}</Provider>}
        }
    };
}
hover_group!(TooltipGroup, "Tooltip", 0, 0);
hover_group!(HoverCardGroup, "HoverCard", 0, 150);

#[derive(Clone)]
struct PopupContext {
    delay_group: Option<DelayGroup>,
    parent: Option<StoredValue<PopupContext>>,
    anchor: String,
    panel: String,
    opened: RwSignal<bool>,
    change: Option<Callback<bool>>,
    disabled: Signal<bool>,
    kind: &'static str,
    config: Floating,
    arrow: bool,
    open_delay: u64,
    close_delay: u64,
    sequence: StoredValue<u64>,
    hover: bool,
    close_item: bool,
    wrap: bool,
    styles: Styles,
    vars: String,
}
impl PopupContext {
    fn set(&self, next: bool) {
        if self.disabled.get_untracked() && next {
            return;
        }
        self.sequence.update_value(|v| *v += 1);
        if self.opened.get_untracked() == next {
            return;
        }
        if let Some(g) = self.delay_group {
            if next {
                if let Some(other) = g.current.get_value()
                    && other != self.opened
                {
                    other.try_set(false);
                }
                g.current.set_value(Some(self.opened));
            } else if g.current.get_value() == Some(self.opened) {
                g.current.set_value(None);
                g.time.set_value(js_sys::Date::now());
            }
        }
        self.opened.set(next);
        if let Some(f) = self.change {
            f.run(next);
        }
    }
    fn close_tree(&self) {
        self.set(false);
        if let Some(parent) = self.parent {
            parent.with_value(|ctx| ctx.close_tree());
        } else if self.config.return_focus
            && let Some(el) = document().get_element_by_id(&self.anchor)
        {
            focus_first(&el);
        }
    }
    fn delay(&self, next: bool) {
        let delay = if let Some(group) = self.delay_group {
            if !next {
                group.close
            } else if group.current.get_value().is_some()
                || js_sys::Date::now() - group.time.get_value() < 300.
            {
                0
            } else {
                group.open
            }
        } else if next {
            self.open_delay
        } else {
            self.close_delay
        };
        if delay == 0 {
            self.set(next);
            return;
        }
        self.sequence.update_value(|v| *v += 1);
        let token = self.sequence.get_value();
        let ctx = self.clone();
        set_timeout(
            move || {
                if ctx.sequence.try_get_value() == Some(token) {
                    ctx.set(next);
                }
            },
            Duration::from_millis(delay),
        );
    }
    fn menu(&self) -> bool {
        self.kind == "Menu"
    }
    fn tooltip(&self) -> bool {
        self.kind == "Tooltip"
    }
    fn focus_item(&self, last: bool) {
        let id = self.panel.clone();
        queue_microtask(move || {
            if let Some(root) = document().get_element_by_id(&id) {
                let items = root
                    .query_selector_all("[role^=menuitem]:not(:disabled)")
                    .unwrap();
                if let Some(el) = items.item(if last {
                    items.length().saturating_sub(1)
                } else {
                    0
                }) {
                    dom::focus(el.unchecked_ref());
                }
            }
        })
    }
}

macro_rules! popup {
    ($name:ident,$kind:literal,$hover:expr,$trap:expr,$delay:expr) => {
        #[component]
        pub fn $name(
            #[prop(optional)] opened: Option<RwSignal<bool>>,
            #[prop(optional)] default_opened: bool,
            #[prop(optional)] on_change: Option<Callback<bool>>,
            #[prop(optional, into)] disabled: Signal<bool>,
            #[prop(default = "bottom")] position: &'static str,
            #[prop(default = 8.)] offset: f64,
            #[prop(optional, into)] width: String,
            #[prop(optional, into)] radius: String,
            #[prop(optional, into)] shadow: String,
            #[prop(optional)] with_arrow: bool,
            #[prop(default = 7.)] arrow_size: f64,
            #[prop(default = true)] close_on_click_outside: bool,
            #[prop(default = true)] close_on_escape: bool,
            #[prop(default=$trap)] trap_focus: bool,
            #[prop(default=$trap)] return_focus: bool,
            #[prop(default = true)] close_on_item_click: bool,
            #[prop(default = true)] wrap: bool,
            #[prop(default=$hover)] hover: bool,
            #[prop(optional)] open_delay: u64,
            #[prop(default=$delay)] close_delay: u64,
            #[prop(optional)] styles: Styles,
            children: Children,
        ) -> impl IntoView {
            let anchor = id("target");
            let opened = opened.unwrap_or_else(|| RwSignal::new(default_opened));
            let mut vars = String::new();
            set(&mut vars, "--popover-radius", &crate::radius(&radius));
            set(
                &mut vars,
                "--popover-shadow",
                &size_var("mantine-shadow", &shadow),
            );
            let config = Floating {
                anchor: anchor.clone(),
                position,
                offset,
                width,
                max_height: f64::INFINITY,
                arrow: if with_arrow { arrow_size } else { 0. },
                close_outside: close_on_click_outside,
                escape: close_on_escape,
                trap_focus,
                return_focus,
            };
            let ctx = PopupContext {
                delay_group: group($kind),
                parent: if $kind == "Menu" {
                    use_context::<SubmenuParent>().map(|s| s.0)
                } else {
                    None
                },
                anchor,
                panel: id("popup"),
                opened,
                change: on_change,
                disabled,
                kind: $kind,
                config,
                arrow: with_arrow,
                open_delay,
                close_delay,
                sequence: StoredValue::new(0),
                hover,
                close_item: close_on_item_click,
                wrap,
                styles: styles.resolve($kind),
                vars,
            };
            view! {<Provider value=ctx>{children()}</Provider>}
        }
    };
}
popup!(Popover, "Popover", false, false, 0);
popup!(HoverCard, "HoverCard", true, false, 150);
popup!(Menu, "Menu", false, true, 100);

#[component]
pub fn PopoverTarget(children: Children) -> impl IntoView {
    let ctx = expect_context::<PopupContext>();
    let (opened, hover, menu, tip) = (ctx.opened, ctx.hover, ctx.menu(), ctx.tooltip());
    let kind = if menu { "menu" } else { "dialog" };
    let anchor = ctx.anchor.clone();
    let panel = ctx.panel.clone();
    let key = StoredValue::new(ctx);
    let enter = move || key.with_value(|ctx| ctx.delay(true));
    let leave = move || key.with_value(|ctx| ctx.delay(false));
    let node = NodeRef::<leptos::html::Span>::new();
    Effect::new(move |_| {
        let Some(root) = node.get() else {
            return;
        };
        let target = root
            .query_selector(FOCUSABLE)
            .ok()
            .flatten()
            .unwrap_or_else(|| root.clone().unchecked_into());
        let _ = target.set_attribute(
            if tip {
                "aria-describedby"
            } else {
                "aria-controls"
            },
            &panel,
        );
        if !tip {
            let _ = target.set_attribute("aria-haspopup", kind);
            let _ = target.set_attribute("aria-expanded", &opened.get().to_string());
        }
    });
    view! {<span id=anchor node_ref=node style="display:inline-flex"
    on:pointerenter=move|_|if hover{enter();}
    on:pointerleave=move|_|if hover{leave();}
    on:focusin=move|_|if hover{enter();}
    on:focusout=move|_|if hover{leave();}
    on:click=move|_|if !hover{key.with_value(|ctx|ctx.set(!opened.get_untracked()));}
    on:keydown=move|e|if menu&&matches!(e.key().as_str(),"ArrowDown"|"ArrowUp"){
        e.prevent_default();key.with_value(|ctx|{ctx.set(true);ctx.focus_item(e.key()=="ArrowUp");});
    }>{children()}</span>}
}

#[component]
pub fn PopoverDropdown(children: ChildrenFn) -> impl IntoView {
    let ctx = expect_context::<PopupContext>();
    let node = NodeRef::<leptos::html::Div>::new();
    let opened = ctx.opened;
    let menu = ctx.menu();
    let tip = ctx.tooltip();
    let hover = ctx.hover;
    let role = if menu {
        "menu"
    } else if tip {
        "tooltip"
    } else {
        "dialog"
    };
    let base = if tip {
        tooltip::TOOLTIP.to_string()
    } else if menu {
        join(&[menu::DROPDOWN, popover::DROPDOWN])
    } else {
        popover::DROPDOWN.into()
    };
    let part = if tip { "tooltip" } else { "dropdown" };
    let class = ctx.styles.classes(part, &base);
    let css = ctx.styles.css(
        part,
        &format!(
            "{FLOAT_CSS}{}{}",
            if ctx.arrow { "overflow:visible;" } else { "" },
            ctx.vars
        ),
    );
    let state = StoredValue::new(ctx.clone());
    ctx.config.clone().attach(
        node,
        opened.into(),
        Callback::new(move |_| state.with_value(|s| s.set(false))),
    );
    let visible = move || opened.get() && !ctx.disabled.get();
    move || {
        visible().then(||view!{
        <div id=ctx.panel.clone() node_ref=node popover="manual" class=class.clone() style=css.clone()
            role=role tabindex="-1" aria-labelledby=(!tip).then(||ctx.anchor.clone()) data-fixed="true"
            on:pointerenter=move|_|if hover{state.with_value(|ctx|ctx.delay(true));}
            on:pointerleave=move|_|if hover{state.with_value(|ctx|ctx.delay(false));}
            on:focusin=move|_|if hover{state.with_value(|ctx|ctx.delay(true));}
            on:focusout=move|_|if hover{state.with_value(|ctx|ctx.delay(false));}
            on:keydown=move|e|if menu{
                if e.default_prevented(){return;}
                let rtl=dom::rtl(&document().document_element().unwrap());
                if ctx.parent.is_some()&&e.key()==if rtl{"ArrowRight"}else{"ArrowLeft"}{
                    e.prevent_default();e.stop_propagation();
                    state.with_value(|s|{s.set(false);if let Some(el)=document().get_element_by_id(&s.anchor){
                        dom::focus(&el.query_selector("[role=menuitem]").ok().flatten().unwrap_or(el));}});
                }else{dom::navigate(&e,"[role=menu]","[role^=menuitem]",true,ctx.wrap,false);}
            }>
            {children()}
            {ctx.arrow.then(||view!{<FloatingArrow tooltip=tip/>})}
        </div>
    })
    }
}

pub use PopoverDropdown as MenuDropdown;
pub use PopoverDropdown as HoverCardDropdown;
pub use PopoverDropdownProps as MenuDropdownProps;
pub use PopoverDropdownProps as HoverCardDropdownProps;
pub use PopoverTarget as MenuTarget;
pub use PopoverTarget as HoverCardTarget;
pub use PopoverTargetProps as MenuTargetProps;
pub use PopoverTargetProps as HoverCardTargetProps;

#[component]
pub fn Tooltip(
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] opened: Option<RwSignal<bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(default = "top")] position: &'static str,
    #[prop(default = 5.)] offset: f64,
    #[prop(optional, into)] width: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] color: String,
    #[prop(optional)] multiline: bool,
    #[prop(optional)] interactive: bool,
    #[prop(optional)] with_arrow: bool,
    #[prop(default = 4.)] arrow_size: f64,
    #[prop(optional)] open_delay: u64,
    #[prop(optional)] close_delay: u64,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let anchor = id("target");
    let opened = opened.unwrap_or_else(|| RwSignal::new(false));
    let mut vars = String::from(
        "padding:calc(var(--mantine-spacing-xs) / 2) var(--mantine-spacing-xs);border:0;",
    );
    set(&mut vars, "--tooltip-radius", &crate::radius(&radius));
    if !color.is_empty() {
        let colors = use_theme().variant(&color, "filled", None);
        set(&mut vars, "--tooltip-bg", &colors.background);
        set(&mut vars, "--tooltip-color", &colors.color);
    }
    if multiline {
        set(&mut vars, "white-space", "normal");
    }
    if interactive {
        set(&mut vars, "pointer-events", "auto");
    }
    let config = Floating {
        anchor: anchor.clone(),
        position,
        offset,
        width,
        max_height: f64::INFINITY,
        arrow: if with_arrow { arrow_size } else { 0. },
        close_outside: true,
        escape: true,
        trap_focus: false,
        return_focus: false,
    };
    let ctx = PopupContext {
        delay_group: group("Tooltip"),
        parent: None,
        anchor,
        panel: id("tooltip"),
        opened,
        change: None,
        disabled,
        kind: "Tooltip",
        config,
        arrow: with_arrow,
        open_delay,
        close_delay,
        sequence: StoredValue::new(0),
        hover: true,
        close_item: false,
        wrap: false,
        styles: styles.resolve("Tooltip"),
        vars,
    };
    view! {<Provider value=ctx>
        <PopoverTarget>{children()}</PopoverTarget>
        <PopoverDropdown>{move||label.get()}</PopoverDropdown>
    </Provider>}
}

#[component]
pub fn MenuItem(
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] close_menu_on_click: Option<bool>,
    #[prop(optional, into)] left_section: Option<ViewFnOnce>,
    #[prop(optional, into)] right_section: Option<ViewFnOnce>,
    #[prop(default = "menuitem")] role: &'static str,
    #[prop(optional, into)] checked: Option<Signal<bool>>,
    #[prop(optional)] on_select: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<PopupContext>();
    let mut vars = String::new();
    if !color.is_empty() {
        let colors = use_theme().variant(&color, "light", None);
        set(&mut vars, "--menu-item-color", &colors.color);
        set(&mut vars, "--menu-item-hover", &colors.background);
    }
    let class = ctx.styles.classes(
        "item",
        &join(&["mantine-focus-auto", menu::ITEM, unstyled_button::ROOT]),
    );
    let style = ctx.styles.css("item", &vars);
    let close = close_menu_on_click.unwrap_or(ctx.close_item);
    view! {<button class=class style=style type="button" tabindex="-1" role=role data-menu-item=""
        aria-checked=move||checked.map(|v|v.get().to_string()) data-disabled=move||flag(disabled.get()) disabled=move||disabled.get()
        on:click=move|_|{
            if close{
                ctx.close_tree();
            }
            if let Some(f)=on_select{f.run(());}
        }>
        {checked.map(|v|view!{<span class=menu::ITEM_INDICATOR>{move||v.get().then_some("✓")}</span>})}
        {left_section.map(|v|view!{<span class=menu::ITEM_SECTION data-position="left">{v.run()}</span>})}
        <span class=menu::ITEM_LABEL>{children()}</span>
        {right_section.map(|v|view!{<span class=menu::ITEM_SECTION data-position="right">{v.run()}</span>})}
    </button>}
}

#[component]
pub fn MenuCheckboxItem(
    #[prop(optional, into)] value: Option<String>,
    #[prop(optional)] checked: Option<RwSignal<bool>>,
    #[prop(optional)] default_checked: bool,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    if let (Some(set), Some(key)) = (use_context::<CheckSet>(), value) {
        let key = StoredValue::new(key);
        let checked = Signal::derive(move || set.0.with(|items| items.contains(&key.get_value())));
        return view! {<MenuItem role="menuitemcheckbox" disabled checked close_menu_on_click=false
        on_select=Callback::new(move|_|{
            let value=key.get_value();
            let next=!checked.get_untracked();
            set.0.update(|items|if next{items.push(value)}else{items.retain(|v|v!=&value)});
            if let Some(cb)=set.1{cb.run(set.0.get_untracked());}
            if let Some(f)=on_change{f.run(next);}
        })>{children()}</MenuItem>}
        .into_any();
    }
    let checked = checked.unwrap_or_else(|| RwSignal::new(default_checked));
    view! {<MenuItem role="menuitemcheckbox" disabled checked=Signal::from(checked) close_menu_on_click=false
    on_select=Callback::new(move|_|{
        checked.update(|v| *v = !*v);
        if let Some(f)=on_change{f.run(checked.get_untracked());}
    })>{children()}</MenuItem>}.into_any()
}

#[derive(Clone, Copy)]
struct CheckSet(RwSignal<Vec<String>>, Option<Callback<Vec<String>>>);
#[component]
pub fn MenuCheckboxGroup(
    #[prop(optional)] value: Option<RwSignal<Vec<String>>>,
    #[prop(optional)] default_value: Vec<String>,
    #[prop(optional)] on_change: Option<Callback<Vec<String>>>,
    children: Children,
) -> impl IntoView {
    let set = CheckSet(
        value.unwrap_or_else(|| RwSignal::new(default_value)),
        on_change,
    );
    view! {<div role="group"><Provider value=set>{children()}</Provider></div>}
}

#[derive(Clone, Copy)]
struct MenuRadio(RwSignal<String>, Option<Callback<String>>);
#[component]
pub fn MenuRadioGroup(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    children: Children,
) -> impl IntoView {
    let state = MenuRadio(
        value.unwrap_or_else(|| RwSignal::new(default_value)),
        on_change,
    );
    view! {<div role="group"><Provider value=state>{children()}</Provider></div>}
}
#[component]
pub fn MenuRadioItem(
    #[prop(into)] value: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let MenuRadio(selected, change) = expect_context();
    let value = StoredValue::new(value);
    view! {<MenuItem role="menuitemradio" disabled checked=Signal::derive(move||selected.get()==value.get_value())
    on_select=Callback::new(move|_|{
        selected.set(value.get_value());
        if let Some(f)=change{f.run(value.get_value());}
    })>{children()}</MenuItem>}
}
#[component]
pub fn MenuLabel(children: Children) -> impl IntoView {
    view! {<div class=menu::LABEL>{children()}</div>}
}
#[component]
pub fn MenuDivider() -> impl IntoView {
    view! {<div class=menu::DIVIDER role="separator"></div>}
}
#[component]
pub fn MenuSearch(
    #[prop(default="Search".into(),into)] placeholder: String,
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional)] on_input: Option<Callback<String>>,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(String::new()));
    view! {<input class=menu::SEARCH type="search" placeholder=placeholder prop:value=move||value.get()
    on:input=move|e|{
        let v=event_target_value(&e);value.set(v.clone());if let Some(f)=on_input{f.run(v);}
    }/>}
}

#[component]
pub fn FloatingArrow(
    #[prop(optional)] tooltip: bool,
    #[prop(default = 7.)] size: f64,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let vars = format!(
        "width:{size}px;height:{size}px;border-radius:{}",
        crate::radius(&radius)
    );
    view! {<span class=styles.classes("arrow",if tooltip{tooltip::ARROW}else{popover::ARROW}) style=styles.css("arrow",&vars)
    data-floating-arrow="" aria-hidden="true"></span>}
}

#[component]
pub fn PopoverContextMenu(
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(default = 500)] long_press_delay: u64,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<PopupContext>();
    let point = NodeRef::<leptos::html::Span>::new();
    let token = StoredValue::new(0usize);
    let cancel = move || token.update_value(|n| *n += 1);
    let key = StoredValue::new(ctx);
    let show = move |x: i32, y: i32| {
        if disabled.get_untracked() {
            return;
        }
        if let Some(el) = point.get_untracked() {
            let style = web_sys::HtmlElement::style(&el);
            let _ = style.set_property("left", &format!("{x}px"));
            let _ = style.set_property("top", &format!("{y}px"));
            key.with_value(|ctx| {
                ctx.set(true);
                if let Some(panel) = document().get_element_by_id(&ctx.panel) {
                    ctx.config.place(&el, panel.unchecked_ref());
                }
                if ctx.menu() {
                    ctx.focus_item(false);
                }
            });
        }
    };
    view! {<span style="display:contents" on:contextmenu=move|e|{
        if !disabled.get_untracked()&&!key.with_value(|s|s.disabled.get_untracked()){
            e.prevent_default();cancel();show(e.client_x(),e.client_y());
        }
    } on:pointerdown=move|e|{
        if e.pointer_type()!="touch"{return;}
        let (x,y)=(e.client_x(),e.client_y());
        cancel();let id=token.get_value();
        set_timeout(move||if token.try_get_value()==Some(id){show(x,y)},Duration::from_millis(long_press_delay));
    } on:pointermove=move|_|cancel() on:pointerup=move|_|cancel() on:pointercancel=move|_|cancel()
        on:keydown=move|e|if e.key()=="ContextMenu"||e.key()=="F10"&&e.shift_key(){
            e.prevent_default();
            let r=event_target::<Element>(&e).get_bounding_client_rect();show(r.left() as i32,r.bottom() as i32);
        }>
        {children()}
        <span id=key.with_value(|s|s.anchor.clone()) node_ref=point aria-hidden="true" style="position:fixed;pointer-events:none;width:0;height:0"></span>
    </span>}
}
pub use PopoverContextMenu as MenuContextMenu;
pub use PopoverContextMenuProps as MenuContextMenuProps;

#[component]
pub fn TooltipFloating(
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(default = 10.)] offset: f64,
    #[prop(default = "right")] position: &'static str,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(default = 300)] z_index: i32,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let opened = RwSignal::new(false);
    let anchor = id("cursor");
    let panel = id("floating-tooltip");
    let node = NodeRef::new();
    let mut config = Floating::at(anchor.clone(), position);
    config.offset = offset;
    config.width = "max-content".into();
    config.max_height = f64::INFINITY;
    config.clone().attach(
        node,
        opened.into(),
        Callback::new(move |_| opened.set(false)),
    );
    let cursor = NodeRef::<leptos::html::Span>::new();
    let track = move |e: web_sys::PointerEvent| {
        if disabled.get_untracked() || e.pointer_type() == "touch" {
            return;
        }
        if let Some(target) = cursor.get_untracked() {
            let style = web_sys::HtmlElement::style(&target);
            let _ = style.set_property("left", &format!("{}px", e.client_x()));
            let _ = style.set_property("top", &format!("{}px", e.client_y()));
            if let Some(el) = node.get_untracked() {
                config.place(&target, &el);
            }
            if !opened.get_untracked() {
                opened.set(true);
            }
        }
    };
    let mut vars = format!(
        "{FLOAT_CSS}z-index:{z_index};pointer-events:none;border:0;padding:calc(var(--mantine-spacing-xs) / 2) var(--mantine-spacing-xs);"
    );
    set(&mut vars, "--tooltip-radius", &crate::radius(&radius));
    if !color.is_empty() {
        let colors = use_theme().variant(&color, "filled", None);
        set(&mut vars, "--tooltip-bg", &colors.background);
        set(&mut vars, "--tooltip-color", &colors.color);
    }
    view! {<span style="display:inline-flex" on:pointerenter=track.clone() on:pointermove=track on:pointerleave=move|_|opened.set(false)
        aria-describedby=panel.clone()>{children()}</span>
        <span node_ref=cursor id=anchor aria-hidden="true" style="position:fixed;width:0;height:0;pointer-events:none"></span>
        {move||(opened.get()&&!disabled.get()).then(||view!{
            <div node_ref=node id=panel.clone() popover="manual" role="tooltip" class=styles.classes("tooltip",tooltip::TOOLTIP)
                style=styles.css("tooltip",&vars)>{move||label.get()}</div>
        })}
    }
}

#[derive(Clone, Copy)]
struct SubmenuParent(StoredValue<PopupContext>);
#[component]
pub fn MenuSub(
    #[prop(optional)] opened: Option<RwSignal<bool>>,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    #[prop(default = "right-start")] position: &'static str,
    #[prop(default = 0.)] offset: f64,
    #[prop(optional, into)] width: String,
    #[prop(optional)] open_delay: u64,
    #[prop(default = 150)] close_delay: u64,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let parent = expect_context::<PopupContext>();
    let parent = SubmenuParent(StoredValue::new(parent));
    let opened = opened.unwrap_or_else(|| RwSignal::new(false));
    let change = Callback::new(move |v| {
        if let Some(cb) = on_change {
            cb.run(v);
        }
    });
    view! {<Provider value=parent><Menu opened on_change=change width position offset hover=true disabled open_delay close_delay
    trap_focus=false return_focus=true>{children()}</Menu></Provider>}
}
#[component]
pub fn MenuSubTarget(children: Children) -> impl IntoView {
    let ctx = expect_context::<PopupContext>();
    let key = StoredValue::new(ctx.clone());
    view! {<div style="display:block" id=ctx.anchor on:pointerenter=move|_|key.with_value(|ctx|ctx.delay(true))
    on:pointerleave=move|_|key.with_value(|ctx|ctx.delay(false)) on:click=move|_|key.with_value(|ctx|{ctx.set(true);ctx.focus_item(false);})
    on:keydown=move|e|{
        if e.key()==if dom::rtl(&document().document_element().unwrap()){"ArrowLeft"}else{"ArrowRight"}{
            e.prevent_default();e.stop_propagation();
            key.with_value(|ctx|{ctx.set(true);ctx.focus_item(false);});
        }
    }>{children()}</div>}
}
#[component]
pub fn MenuSubItem(
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] left_section: Option<ViewFnOnce>,
    #[prop(optional, into)] right_section: Option<ViewFnOnce>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<PopupContext>();
    let opened = ctx.opened;
    let left = move || left_section.map(ViewFnOnce::run);
    let right = move || {
        right_section.map(ViewFnOnce::run).unwrap_or_else(||view!{
        <svg class=menu::CHEVRON viewBox="0 0 16 16" aria-hidden="true"><path d="M6 4L10 8L6 12" fill="none" stroke="currentColor" stroke-width="1.5"/></svg>
    }.into_any())
    };
    view! {<MenuItem disabled color left_section=left right_section=right close_menu_on_click=false
    attr:aria-haspopup="menu" attr:aria-expanded=move||opened.get().to_string() attr:aria-controls=ctx.panel>{children()}</MenuItem>}
}
pub use PopoverDropdown as MenuSubDropdown;
pub use PopoverDropdown as MenubarDropdown;
pub use PopoverDropdownProps as MenuSubDropdownProps;
pub use PopoverDropdownProps as MenubarDropdownProps;

#[derive(Clone, Copy)]
struct Bar {
    active: RwSignal<Option<RwSignal<bool>>>,
    focus: RwSignal<Option<RwSignal<bool>>>,
    position: &'static str,
    wrap: bool,
}
#[component]
pub fn Menubar(
    #[prop(optional)] styles: Styles,
    #[prop(default = "bottom-start")] position: &'static str,
    #[prop(default = true)] wrap: bool,
    children: Children,
) -> impl IntoView {
    let bar = Bar {
        active: RwSignal::new(None),
        focus: RwSignal::new(None),
        position,
        wrap,
    };
    view! {<div role="menubar" class=styles.classes("root",menubar::ROOT) style=styles.css("root","")
        on:keydown=move|e:web_sys::KeyboardEvent|{
            if e.default_prevented(){return;}
            if matches!(e.key().as_str(),"ArrowLeft"|"ArrowRight"|"Home"|"End"){
                if let Some(t)=e.target().and_then(|v|v.dyn_into::<Element>().ok())
                    &&let Ok(Some(root))=t.closest("[role=menu]")&&let Some(id)=root.get_attribute("aria-labelledby")
                    &&let Some(item)=document().get_element_by_id(&id){
                        dom::navigate_from(&e,&item,"[role=menubar]","[data-menubar-target]",false,wrap,false);
                    }else{dom::navigate(&e,"[role=menubar]","[data-menubar-target]",false,wrap,false);}
            }
        }>
        <Provider value=bar>{children()}</Provider>
    </div>}
}
#[component]
pub fn MenubarMenu(
    #[prop(optional, into)] width: String,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let bar = expect_context::<Bar>();
    let opened = RwSignal::new(false);
    let change = Callback::new(move |next| {
        if next {
            if let Some(old) = bar.active.get_untracked()
                && old != opened
            {
                old.try_set(false);
            }
            bar.active.set(Some(opened));
        } else if bar.active.get_untracked() == Some(opened) {
            bar.active.set(None);
        }
        if let Some(f) = on_change {
            f.run(next);
        }
    });
    view! {<Menu opened on_change=change width styles trap_focus=false position=bar.position wrap=bar.wrap>{children()}</Menu>}
}
#[component]
pub fn MenubarTarget(
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<PopupContext>();
    let opened = ctx.opened;
    let bar = use_context::<Bar>();
    if let Some(bar) = bar
        && bar.focus.get_untracked().is_none()
        && !disabled.get_untracked()
    {
        bar.focus.set(Some(opened));
    }
    let key = StoredValue::new(ctx);
    let focus = move || {
        if let Some(bar) = bar {
            bar.focus.set(Some(opened));
            if bar.active.get_untracked().is_some() && !opened.get_untracked() {
                key.with_value(|ctx| ctx.set(true));
            }
        }
    };
    view! {<button id=key.with_value(|s|s.anchor.clone()) role="menuitem" type="button" class=join(&["mantine-focus-auto",menubar::TARGET,unstyled_button::ROOT])
    data-menubar-target="" data-active=move||flag(opened.get()) disabled=move||disabled.get() aria-haspopup="menu"
    aria-controls=key.with_value(|s|s.panel.clone()) aria-expanded=move||opened.get().to_string()
    tabindex=move||if bar.is_none_or(|bar|bar.focus.get()==Some(opened)){0}else{-1}
    on:focus=move|_|focus() on:pointerenter=move|_|if bar.is_some_and(|b|b.active.get_untracked().is_some()){focus();}
    on:keydown=move|e|if matches!(e.key().as_str(),"ArrowUp"|"ArrowDown"){
        e.prevent_default();key.with_value(|ctx|{ctx.set(true);ctx.focus_item(e.key()=="ArrowUp");});
    }
    on:click=move|_|key.with_value(|ctx|ctx.set(!opened.get_untracked()))>{children()}</button>}
}
