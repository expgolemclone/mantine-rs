use crate::{
    Button, CloseButton, FocusTrap, Group, OptionalPortal, classes::tour as css, dom, theme::*,
};
use gloo_events::{EventListener, EventListenerOptions};
use leptos::{context::Provider, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::{Element, KeyboardEvent, ScrollIntoViewOptions, ScrollLogicalPosition};

#[derive(Clone, Copy)]
pub struct TourController {
    pub active: RwSignal<bool>,
    pub step: RwSignal<usize>,
    pub count: usize,
    close_cb: Option<Callback<()>>,
    change: Option<Callback<usize>>,
}
impl TourController {
    pub fn new(count: usize) -> Self {
        Self {
            active: RwSignal::new(false),
            step: RwSignal::new(0),
            count,
            close_cb: None,
            change: None,
        }
    }
    pub fn go_to(self, index: usize) {
        if index >= self.count || index == self.step.get_untracked() {
            return;
        }
        self.step.set(index);
        if let Some(f) = self.change {
            f.run(index);
        }
    }
    pub fn start(self, index: usize) {
        self.go_to(index);
        self.active.set(true);
    }
    pub fn next(self) {
        let next = self.step.get_untracked() + 1;
        if next >= self.count {
            self.close();
        } else {
            self.go_to(next);
        }
    }
    pub fn previous(self) {
        self.go_to(self.step.get_untracked().saturating_sub(1));
    }
    pub fn close(self) {
        if self.active.get_untracked() {
            self.active.set(false);
            if let Some(cb) = self.close_cb {
                cb.run(());
            }
        }
    }
}

#[derive(Clone)]
pub struct TourLabels {
    pub skip: String,
    pub back: String,
    pub next: String,
    pub close: String,
    pub beacon: String,
    pub counter: fn(usize, usize) -> String,
}
impl Default for TourLabels {
    fn default() -> Self {
        Self {
            skip: "Skip".into(),
            back: "Back".into(),
            next: "Next".into(),
            close: "Close".into(),
            beacon: "Start tour".into(),
            counter: |i, n| format!("{i} of {n}"),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Bounds {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}
fn bounds(target: &Element, pad: f64) -> Bounds {
    let r = target.get_bounding_client_rect();
    Bounds {
        left: r.left() - pad,
        top: r.top() - pad,
        width: r.width() + pad * 2.,
        height: r.height() + pad * 2.,
    }
}
fn watch_target(target: String, pad: f64, scroll: bool) -> RwSignal<Option<Bounds>> {
    let rect = RwSignal::new(None);
    Effect::new(move |_| {
        if target.is_empty() {
            return;
        }
        let Ok(Some(el)) = document().query_selector(&target) else {
            return;
        };
        if scroll {
            let options = ScrollIntoViewOptions::new();
            options.set_block(ScrollLogicalPosition::Nearest);
            options.set_inline(ScrollLogicalPosition::Nearest);
            el.scroll_into_view_with_scroll_into_view_options(&options);
        }
        let item = el.clone();
        let refresh = move || {
            let next = Some(bounds(&item, pad));
            if next != rect.get_untracked() {
                rect.set(next);
            }
        };
        refresh();
        dom::observe(&[&el], refresh.clone());
        let update = refresh.clone();
        StoredValue::new_local(EventListener::new_with_options(
            &document(),
            "scroll",
            EventListenerOptions::run_in_capture_phase(),
            move |_| update(),
        ));
        StoredValue::new_local(EventListener::new(&window(), "resize", move |_| refresh()));
    });
    rect
}

#[derive(Clone)]
struct TourContext {
    ctrl: TourController,
    labels: TourLabels,
    styles: Styles,
    color: String,
    target: RwSignal<Option<Bounds>>,
    title: String,
    body: String,
    has_title: RwSignal<bool>,
    has_body: RwSignal<bool>,
}
pub fn use_tour() -> TourController {
    expect_context::<TourContext>().ctrl
}

#[component]
pub fn TourProvider(
    controller: TourController,
    #[prop(optional)] labels: TourLabels,
    #[prop(optional, into)] color: String,
    #[prop(optional)] styles: Styles,
    #[prop(optional, into)] target: String,
    #[prop(default = 8.)] spotlight_padding: f64,
    #[prop(default = true)] with_scroll_into_view: bool,
    children: Children,
) -> impl IntoView {
    let target = watch_target(target, spotlight_padding, with_scroll_into_view);
    let ctx = TourContext {
        ctrl: controller,
        labels,
        styles,
        color,
        target,
        title: id("tour-title"),
        body: id("tour-body"),
        has_title: RwSignal::new(false),
        has_body: RwSignal::new(false),
    };
    view! {<Provider value=ctx>{children()}</Provider>}
}

#[component]
pub fn TourTitle(children: Children) -> impl IntoView {
    let ctx = expect_context::<TourContext>();
    let present = ctx.has_title;
    present.set(true);
    on_cleanup(move || {
        present.try_set(false);
    });
    view! {<div id=ctx.title class=ctx.styles.classes("title",css::TITLE) style=ctx.styles.css("title","")>{children()}</div>}
}
#[component]
pub fn TourBody(children: Children) -> impl IntoView {
    let ctx = expect_context::<TourContext>();
    let present = ctx.has_body;
    present.set(true);
    on_cleanup(move || {
        present.try_set(false);
    });
    view! {<div id=ctx.body class=ctx.styles.classes("body",css::BODY) style=ctx.styles.css("body","")>{children()}</div>}
}
#[component]
pub fn TourCloseButton() -> impl IntoView {
    let ctx = expect_context::<TourContext>();
    let ctrl = ctx.ctrl;
    view! {<CloseButton size="sm" attr:aria-label=ctx.labels.close
    styles=Styles::default().class("root",ctx.styles.classes("closeButton",css::CLOSE_BUTTON))
    on:click=move|_|ctrl.close()/>}
}
#[component]
pub fn TourNavigation() -> impl IntoView {
    let TourContext {
        ctrl,
        labels,
        styles,
        color,
        ..
    } = expect_context();
    let counter = labels.counter;
    let counter_class = styles.classes("stepCounter", css::STEP_COUNTER);
    let next = labels.next;
    let end = labels.close;
    view! {<div class=styles.classes("navigation",css::NAVIGATION) style=styles.css("navigation","")>
        <Group justify="space-between" wrap="nowrap">
            <Button variant="default" size="compact-sm" on:click=move|_|ctrl.close()>{labels.skip}</Button>
            <span class=counter_class aria-live="polite">{move||counter(ctrl.step.get()+1,ctrl.count)}</span>
            <Group gap="xs" wrap="nowrap">
                {move||(ctrl.step.get()>0).then(||{let back=labels.back.clone();view!{<Button variant="default" size="compact-sm" on:click=move|_|ctrl.previous()>{back}</Button>}})}
                <Button size="compact-sm" color on:click=move|_|ctrl.next()>
                    {move||if ctrl.step.get()+1==ctrl.count{end.clone()}else{next.clone()}}
                </Button>
            </Group>
        </Group>
    </div>}
}

#[component]
pub fn TourBeacon(
    #[prop(into)] target: String,
    #[prop(optional)] step: usize,
    #[prop(default="Start tour".into(),into)] aria_label: String,
    #[prop(optional, into)] color: String,
    #[prop(default = 12.)] size: f64,
    #[prop(optional)] on_open: Option<Callback<usize>>,
) -> impl IntoView {
    let target = watch_target(target, 0., false);
    let ctrl = use_tour();
    let mut vars = format!("--tour-beacon-size:{size}px;");
    if !color.is_empty() {
        set(&mut vars, "--tour-beacon-color", &crate::color(&color));
    }
    view! {<button type="button" class=css::BEACON style=vars aria-label=aria_label hidden=move||target.get().is_none()
        style:left=move||target.get().map(|r|format!("{}px",r.left+r.width-size/2.))
        style:top=move||target.get().map(|r|format!("{}px",r.top-size/2.))
        on:click=move|_|{ctrl.start(step);if let Some(cb)=on_open{cb.run(step);}}>
        <span class=css::BEACON_PULSE></span>
    </button>}
}

#[component]
pub fn TourOverlay(
    #[prop(default = 4.)] spotlight_radius: f64,
    #[prop(optional)] with_overlay_interaction: bool,
    #[prop(optional)] close_on_click: bool,
) -> impl IntoView {
    let ctx = expect_context::<TourContext>();
    let ctrl = ctx.ctrl;
    let path = move || {
        let mut d = String::from("M0 0H100000V100000H0Z");
        if let Some(b) = ctx.target.get() {
            let r = spotlight_radius
                .min(b.width / 2.)
                .min(b.height / 2.)
                .max(0.);
            let (x, y, w, h) = (b.left, b.top, b.width, b.height);
            let (right, bottom) = (x + w, y + h);
            d.push_str(&format!("M{} {y}H{}Q{right} {y} {right} {}V{}Q{right} {bottom} {} {bottom}H{}Q{x} {bottom} {x} {}V{}Q{x} {y} {} {y}Z",x+r,right-r,y+r,bottom-r,right-r,x+r,bottom-r,y+r,x+r));
        }
        d
    };
    view! {<svg role="presentation" class=ctx.styles.classes("overlay",css::OVERLAY) width="100%" height="100%"
        data-with-overlay-interaction=flag(with_overlay_interaction) on:mousedown=move|e|e.prevent_default()
        on:click=move|_|if close_on_click{ctrl.close();}>
        <path d=path fill-rule="evenodd" fill="var(--tour-overlay-color)" style="pointer-events:visiblePainted"/>
    </svg>}
}

#[component]
pub fn TourTooltip(
    #[prop(default = "bottom")] position: &'static str,
    #[prop(default = 360.)] max_width: f64,
    #[prop(default = true)] trap_focus: bool,
    #[prop(optional)] with_close_button: bool,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<TourContext>();
    let ctrl = ctx.ctrl;
    let node = NodeRef::<leptos::html::Div>::new();
    let size = RwSignal::new([0.; 2]);
    Effect::new(move |_| {
        if let Some(el) = node.get() {
            let element = el.clone();
            let measure = move || {
                let r = element.get_bounding_client_rect();
                size.set([r.width(), r.height()]);
            };
            measure();
            dom::observe(&[&el], measure);
        }
    });
    let pos = Memo::new(move |_| {
        let target = ctx.target.get()?;
        if position == "center" {
            return None;
        }
        let [w, h] = size.get();
        let doc = document().document_element().unwrap();
        let (vw, vh) = (
            f64::from(doc.client_width()),
            f64::from(doc.client_height()),
        );
        let mut left = target.left + (target.width - w) / 2.;
        let mut top = target.top + (target.height - h) / 2.;
        let side = position.split('-').next().unwrap_or(position);
        let after = target.top + target.height + 10.;
        let before = target.top - h - 10.;
        match side {
            "right" | "left" => {
                let x = target.left + target.width + 10.;
                let other = target.left - w - 10.;
                left = if (side == "right" && x + w <= vw) || other < 0. {
                    x
                } else {
                    other
                };
                if position.ends_with("start") {
                    top = target.top;
                } else if position.ends_with("end") {
                    top = target.top + target.height - h;
                }
            }
            _ => {
                top = if (side == "top" && before >= 0.) || after + h > vh {
                    before
                } else {
                    after
                };
                if position.ends_with("start") {
                    left = target.left;
                } else if position.ends_with("end") {
                    left = target.left + target.width - w;
                }
            }
        }
        Some((
            left.clamp(8., (vw - w - 8.).max(8.)),
            top.clamp(8., (vh - h - 8.).max(8.)),
        ))
    });
    let label = move || {
        (!ctx.has_title.get()).then(|| (ctx.labels.counter)(ctrl.step.get() + 1, ctrl.count))
    };
    view! {<div class=ctx.styles.classes("tooltip",css::TOOLTIP) style=ctx.styles.css("tooltip",&format!("width:min({max_width}px,calc(100vw - 16px));max-height:calc(100dvh - 16px);overflow:auto"))
        node_ref=node role="dialog" aria-modal=flag(trap_focus) tabindex="-1" aria-label=label
        aria-labelledby=move||ctx.has_title.get().then(||ctx.title.clone())
        aria-describedby=move||ctx.has_body.get().then(||ctx.body.clone())
        data-centered=move||flag(pos.get().is_none()) style:left=move||pos.get().map(|(x,_)|format!("{x}px"))
        style:top=move||pos.get().map(|(_,y)|format!("{y}px"))>
        <FocusTrap active=trap_focus>
            {with_close_button.then(||view!{<TourCloseButton/>})}
            {children()}
        </FocusTrap>
    </div>}
}

#[component]
pub fn TourRoot(
    controller: TourController,
    #[prop(optional, into)] target: String,
    #[prop(default = true)] within_portal: bool,
    #[prop(default = true)] with_keyboard_navigation: bool,
    #[prop(default = true)] close_on_escape: bool,
    #[prop(default = true)] with_scroll_into_view: bool,
    #[prop(default = 8.)] spotlight_padding: f64,
    #[prop(default = 10000)] z_index: i32,
    #[prop(optional, into)] color: String,
    #[prop(default="rgba(0,0,0,.5)".into(),into)] overlay_color: String,
    #[prop(optional, into)] tooltip_shadow: String,
    #[prop(optional)] labels: TourLabels,
    #[prop(optional)] styles: Styles,
    children: ChildrenFn,
) -> impl IntoView {
    let ctrl = controller;
    Effect::new(move |_| {
        if !ctrl.active.get() {
            return;
        }
        StoredValue::new_local(EventListener::new_with_options(
            &document(),
            "keydown",
            EventListenerOptions::enable_prevent_default(),
            move |e| {
                let e = e.unchecked_ref::<KeyboardEvent>();
                if e.default_prevented()
                    || e.is_composing()
                    || e.ctrl_key()
                    || e.meta_key()
                    || e.alt_key()
                {
                    return;
                }
                let key = e.key();
                if key == "Escape" && close_on_escape {
                    e.prevent_default();
                    ctrl.close();
                    return;
                }
                if !with_keyboard_navigation || !matches!(key.as_str(), "ArrowLeft" | "ArrowRight")
                {
                    return;
                }
                if let Some(el) = e.target().and_then(|t| t.dyn_into::<Element>().ok())
                    && el
                        .closest("input,textarea,select,[contenteditable]")
                        .ok()
                        .flatten()
                        .is_some()
                {
                    return;
                }
                let rtl = dom::rtl(&document().document_element().unwrap());
                e.prevent_default();
                if (key == "ArrowRight") != rtl {
                    ctrl.next();
                } else {
                    ctrl.previous();
                }
            },
        ));
    });
    let mut vars = format!("--tour-z-index:{z_index};--tour-overlay-color:{overlay_color};");
    if !color.is_empty() {
        set(&mut vars, "--tour-color", &crate::color(&color));
    }
    set(
        &mut vars,
        "--tour-tooltip-shadow",
        &size_var("mantine-shadow", &tooltip_shadow),
    );
    let class = styles.classes("root", css::ROOT);
    let style = styles.css("root", &vars);
    view! {<OptionalPortal within_portal>
        {let children=children.clone();let class=class.clone();let style=style.clone();
         let (target,labels,color,styles)=(target.clone(),labels.clone(),color.clone(),styles.clone());
         view!{<div class=class style=style>
            {move||ctrl.active.get().then(||{
                let children=children.clone();
                view!{<TourProvider controller labels=labels.clone() target=target.clone() color=color.clone() styles=styles.clone() spotlight_padding with_scroll_into_view>
                    {children()}
                </TourProvider>}
            })}
         </div>}}
    </OptionalPortal>}
}

#[slot]
pub struct TourStep {
    #[prop(optional, into)]
    pub target: String,
    #[prop(optional, into)]
    pub title: String,
    #[prop(optional)]
    pub position: Option<&'static str>,
    #[prop(optional)]
    pub with_overlay: Option<bool>,
    #[prop(optional)]
    pub spotlight_padding: Option<f64>,
    #[prop(optional)]
    pub spotlight_radius: Option<f64>,
    #[prop(optional)]
    pub on_open: Option<Callback<()>>,
    #[prop(optional)]
    pub on_close: Option<Callback<()>>,
    pub children: ChildrenFn,
}

#[component]
pub fn Tour(
    tour_step: Vec<TourStep>,
    #[prop(optional)] controller: Option<TourController>,
    #[prop(optional)] active: Option<RwSignal<bool>>,
    #[prop(optional)] step: Option<RwSignal<usize>>,
    #[prop(optional)] default_step: usize,
    #[prop(default = "guided")] mode: &'static str,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional)] on_step_change: Option<Callback<usize>>,
    #[prop(optional)] on_step_open: Option<Callback<usize>>,
    #[prop(optional)] on_step_close: Option<Callback<usize>>,
    #[prop(default = true)] with_overlay: bool,
    #[prop(optional)] with_overlay_interaction: bool,
    #[prop(default = true)] with_close_button: bool,
    #[prop(default = true)] with_keyboard_navigation: bool,
    #[prop(default = true)] with_scroll_into_view: bool,
    #[prop(default = true)] close_on_escape: bool,
    #[prop(optional)] close_on_overlay_click: bool,
    #[prop(default = true)] within_portal: bool,
    #[prop(default = 8.)] spotlight_padding: f64,
    #[prop(default = 4.)] spotlight_radius: f64,
    #[prop(default = 10000)] z_index: i32,
    #[prop(default = 360.)] max_width: f64,
    #[prop(optional, into)] color: String,
    #[prop(default="rgba(0,0,0,.5)".into(),into)] overlay_color: String,
    #[prop(optional, into)] tooltip_shadow: String,
    #[prop(optional)] labels: TourLabels,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let count = tour_step.len();
    let steps = StoredValue::new(tour_step);
    let mut ctrl = controller.unwrap_or_else(|| TourController::new(count));
    ctrl.count = count;
    ctrl.change = on_step_change;
    ctrl.close_cb = on_close;
    if let Some(active) = active {
        ctrl.active = active;
    }
    if let Some(step) = step {
        ctrl.step = step;
    } else if controller.is_none() {
        ctrl.step.set(default_step.min(count.saturating_sub(1)));
    }
    let beacon = RwSignal::new(mode == "beacon");
    Effect::new(move |previous: Option<Option<usize>>| {
        let index = (ctrl.active.get() && !beacon.get())
            .then(|| ctrl.step.get())
            .filter(|i| *i < count);
        if previous != Some(index) {
            if let Some(i) = previous.flatten() {
                if let Some(f) = steps.with_value(|s| s[i].on_close) {
                    f.run(());
                }
                if let Some(f) = on_step_close {
                    f.run(i);
                }
            }
            if let Some(i) = index {
                if let Some(f) = steps.with_value(|s| s[i].on_open) {
                    f.run(());
                }
                if let Some(f) = on_step_open {
                    f.run(i);
                }
            }
        }
        if !ctrl.active.get() && mode == "beacon" && !beacon.get_untracked() {
            beacon.set(true);
        }
        index
    });
    let styles = styles.resolve("Tour");
    move || {
        let index = ctrl.step.get();
        if index >= count {
            return ().into_any();
        }
        let markers = beacon.get();
        let (target, title, body, position, overlay, pad, radius) = steps.with_value(|s| {
            let step = &s[index];
            (
                if markers {
                    String::new()
                } else {
                    step.target.clone()
                },
                step.title.clone(),
                step.children.clone(),
                step.position.unwrap_or("bottom"),
                step.with_overlay.unwrap_or(with_overlay),
                step.spotlight_padding.unwrap_or(spotlight_padding),
                step.spotlight_radius.unwrap_or(spotlight_radius),
            )
        });
        let marker = labels.beacon.clone();
        view!{<TourRoot controller=ctrl target within_portal with_keyboard_navigation close_on_escape
            with_scroll_into_view spotlight_padding=pad z_index color=color.clone() overlay_color=overlay_color.clone()
            tooltip_shadow=tooltip_shadow.clone() labels=labels.clone() styles=styles.clone()>
            {if markers{
                steps.with_value(|steps|steps.iter().enumerate().map(|(i,s)|view!{
                    <TourBeacon target=s.target.clone() step=i aria_label=format!("{marker}: {}",s.title)
                        on_open=Callback::new(move|_|beacon.set(false))/>
                }).collect_view().into_any())
            }else{
                let title=title.clone();let body=body.clone();
                view!{
                    {overlay.then(||view!{<TourOverlay spotlight_radius=radius with_overlay_interaction close_on_click=close_on_overlay_click/>})}
                    <TourTooltip position max_width with_close_button trap_focus=overlay&&!with_overlay_interaction>
                        {(!title.is_empty()).then(||view!{<TourTitle>{title}</TourTitle>})}
                        <TourBody>{body()}</TourBody><TourNavigation/>
                    </TourTooltip>
                }.into_any()
            }}
        </TourRoot>}.into_any()
    }
}
