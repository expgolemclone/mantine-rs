use crate::{
    AccordionChevron, VisuallyHidden,
    classes::{carousel as css, unstyled_button},
    dom,
    theme::*,
};
use leptos::{context::Provider, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::{Element, PointerEvent};

#[derive(Clone, Copy)]
pub struct CarouselController {
    pub selected: RwSignal<usize>,
    pub snaps: ReadSignal<Vec<f64>>,
    update: WriteSignal<Vec<f64>>,
    cyclic: StoredValue<bool>,
    change: StoredValue<Option<Callback<usize>>>,
}
impl Default for CarouselController {
    fn default() -> Self {
        Self::new(0)
    }
}
impl CarouselController {
    pub fn new(initial_slide: usize) -> Self {
        let (snaps, update) = signal(vec![]);
        Self {
            selected: RwSignal::new(initial_slide),
            snaps,
            update,
            cyclic: StoredValue::new(false),
            change: StoredValue::new(None),
        }
    }
    pub fn scroll_to(self, index: usize) {
        let count = self.snaps.with_untracked(Vec::len);
        let index = if count == 0 {
            index
        } else {
            index.min(count - 1)
        };
        if self.selected.get_untracked() != index {
            self.selected.set(index);
            if let Some(change) = self.change.get_value() {
                change.run(index);
            }
        }
    }
    pub fn can_scroll(self, next: bool) -> bool {
        let n = self.snaps.with(Vec::len);
        n > 1
            && (self.cyclic.get_value()
                || if next {
                    self.selected.get() < n - 1
                } else {
                    self.selected.get() > 0
                })
    }
    pub fn next(self) {
        self.step(true);
    }
    pub fn previous(self) {
        self.step(false);
    }
    fn step(self, next: bool) {
        let count = self.snaps.with_untracked(Vec::len);
        if count < 2 {
            return;
        }
        let last = count - 1;
        let current = self.selected.get_untracked().min(last);
        self.scroll_to(match (next, self.cyclic.get_value()) {
            (true, true) if current == last => 0,
            (false, true) if current == 0 => last,
            (true, _) => current + 1,
            _ => current.saturating_sub(1),
        });
    }
}

#[derive(Clone)]
struct Slides {
    orientation: &'static str,
    styles: Styles,
}
#[component]
pub fn CarouselSlide(
    #[prop(default="Carousel slide".into(),into)] aria_label: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<Slides>();
    view! {<div class=styles.classes("slide",&ctx.styles.classes("slide",css::SLIDE)) style=styles.css("slide",&ctx.styles.css("slide",""))
    role="group" aria-roledescription="slide" aria-label=aria_label data-orientation=ctx.orientation>{children()}</div>}
}

#[derive(Clone, Copy)]
struct Track {
    vertical: bool,
    group: usize,
    align: &'static str,
    contain: bool,
}
impl Track {
    fn measure(self, viewport: &Element, container: &Element) -> Vec<f64> {
        let rect = viewport.get_bounding_client_rect();
        let size = if self.vertical {
            rect.height()
        } else {
            rect.width()
        };
        // getBoundingClientRect includes transforms on ancestors (e.g. an opening dialog).
        // Snap distances are local CSS pixels, not the scaled, visible screen distance.
        let layout = if self.vertical {
            viewport.client_height()
        } else {
            viewport.client_width()
        } as f64;
        let scale = if layout > 0. && size > 0. && (size - layout).abs() > 0.5 {
            size / layout
        } else {
            1.
        };
        let size = size / scale;
        let children = container.children();
        let rtl = !self.vertical && dom::rtl(container);
        let mut starts = Vec::new();
        let mut end: f64 = 0.;
        let track = container.get_bounding_client_rect();
        for i in 0..children.length() {
            let r = children.item(i).unwrap().get_bounding_client_rect();
            let (x, len) = if self.vertical {
                (r.top() - track.top(), r.height())
            } else if rtl {
                (track.right() - r.right(), r.width())
            } else {
                (r.left() - track.left(), r.width())
            };
            let (x, len) = (x / scale, len / scale);
            let pad = if container
                .closest("[data-include-gap-in-size]")
                .ok()
                .flatten()
                .is_some()
            {
                let key = if self.vertical {
                    "padding-bottom"
                } else {
                    "padding-inline-end"
                };
                window()
                    .get_computed_style(&children.item(i).unwrap())
                    .ok()
                    .flatten()
                    .and_then(|s| s.get_property_value(key).ok())
                    .and_then(|s| s.trim_end_matches("px").parse::<f64>().ok())
                    .unwrap_or_default()
            } else {
                0.
            };
            end = x + len - pad;
            starts.push((x, end));
        }
        let mut snaps = starts
            .chunks(self.group.max(1))
            .map(|chunk| {
                let from = chunk[0].0;
                let to = chunk.last().unwrap().1;
                let offset = match self.align {
                    "end" => to - size,
                    "start" => from,
                    _ => (from + to - size) / 2.,
                };
                if self.contain {
                    offset.clamp(0., (end - size).max(0.))
                } else {
                    offset
                }
            })
            .collect::<Vec<_>>();
        snaps.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        snaps
    }
}

#[derive(Clone, Copy)]
struct Swipe {
    id: i32,
    start: f64,
    cross: f64,
    rtl: bool,
}

#[component]
pub fn Carousel(
    #[prop(optional)] controller: Option<CarouselController>,
    #[prop(optional)] selected: Option<RwSignal<usize>>,
    #[prop(optional)] initial_slide: usize,
    #[prop(default = 1)] slides_to_scroll: usize,
    #[prop(default="100%".into(),into)] slide_size: String,
    #[prop(default="0".into(),into)] slide_gap: String,
    #[prop(default = "horizontal")] orientation: &'static str,
    #[prop(default = "center")] align: &'static str,
    #[prop(optional, into)] height: String,
    #[prop(default = true)] include_gap_in_size: bool,
    #[prop(default = true)] contain_scroll: bool,
    #[prop(default = true)] with_controls: bool,
    #[prop(optional)] with_indicators: bool,
    #[prop(default = true)] with_keyboard_events: bool,
    #[prop(default = true)] with_live_region: bool,
    #[prop(default = true)] draggable: bool,
    #[prop(optional)] looping: bool,
    #[prop(default = 26.)] control_size: f64,
    #[prop(default="sm".into(),into)] controls_offset: String,
    #[prop(default = 300)] duration: u32,
    #[prop(default = 24.)] drag_threshold: f64,
    #[prop(default = "media")] kind: &'static str,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] aria_label: String,
    #[prop(default="Previous slide".into(),into)] previous_label: String,
    #[prop(default="Next slide".into(),into)] next_label: String,
    #[prop(optional, into)] previous_control_icon: Option<ViewFnOnce>,
    #[prop(optional, into)] next_control_icon: Option<ViewFnOnce>,
    #[prop(optional)] on_slide_change: Option<Callback<usize>>,
    #[prop(optional)] on_previous_slide: Option<Callback<()>>,
    #[prop(optional)] on_next_slide: Option<Callback<()>>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let mut ctrl = controller.unwrap_or_else(|| CarouselController::new(initial_slide));
    if let Some(value) = selected {
        ctrl.selected = value;
    }
    ctrl.cyclic.set_value(looping);
    ctrl.change.set_value(on_slide_change);
    let selected = ctrl.selected;
    let vertical = orientation == "vertical";
    let styles = styles.resolve("Carousel");
    let track = Track {
        vertical,
        group: slides_to_scroll,
        align,
        contain: contain_scroll,
    };
    let viewport = NodeRef::<leptos::html::Div>::new();
    let container = NodeRef::<leptos::html::Div>::new();
    let rtl = RwSignal::new(false);
    let drag = RwSignal::new(None::<Swipe>);
    let distance = RwSignal::new(0.);
    let reduced = window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|q| q.matches());
    let duration = if reduced { 0 } else { duration };
    Effect::new(move |_| {
        let (Some(viewport), Some(container)) = (viewport.get(), container.get()) else {
            return;
        };
        let (v, c) = (viewport.clone(), container.clone());
        let measure = move || {
            let snaps = track.measure(&v, &c);
            rtl.set(!vertical && dom::rtl(&v));
            if ctrl.snaps.with_untracked(|s| *s != snaps) {
                let n = snaps.len();
                ctrl.update.set(snaps);
                if n > 0 && selected.get_untracked() >= n {
                    ctrl.scroll_to(n - 1);
                }
            }
        };
        measure();
        dom::observe(&[&viewport, &container], measure.clone());
        dom::watch_children(&container, measure);
    });
    let step = move |forward: bool| {
        ctrl.step(forward);
        if let Some(f) = if forward {
            on_next_slide
        } else {
            on_previous_slide
        } {
            f.run(());
        }
    };
    let key = move |e: web_sys::KeyboardEvent| {
        if !with_keyboard_events
            || e.is_composing()
            || e.default_prevented()
            || e.alt_key()
            || e.meta_key()
            || e.ctrl_key()
        {
            return;
        }
        if let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok())
            && target
                .closest("input,textarea,select,[contenteditable]")
                .ok()
                .flatten()
                .is_some()
        {
            return;
        }
        match e.key().as_str() {
            "ArrowLeft" if !vertical => step(rtl.get_untracked()),
            "ArrowRight" if !vertical => step(!rtl.get_untracked()),
            "ArrowUp" if vertical => step(false),
            "ArrowDown" if vertical => step(true),
            "Home" => ctrl.scroll_to(0),
            "End" => ctrl.scroll_to(usize::MAX),
            _ => return,
        }
        e.prevent_default();
        e.stop_propagation();
    };
    let coords = move |e: &PointerEvent| {
        let (x, y) = (f64::from(e.client_x()), f64::from(e.client_y()));
        if vertical { (y, x) } else { (x, y) }
    };
    let down = move |e: PointerEvent| {
        if !draggable || !e.is_primary() || e.button() != 0 {
            return;
        }
        let (start, cross) = coords(&e);
        drag.set(Some(Swipe {
            id: e.pointer_id(),
            start,
            cross,
            rtl: rtl.get_untracked(),
        }));
    };
    let moved = move |e: PointerEvent| {
        let Some(p) = drag.get_untracked().filter(|p| p.id == e.pointer_id()) else {
            return;
        };
        let (main, cross) = coords(&e);
        let delta = main - p.start;
        if delta.abs() <= 4. || (cross - p.cross).abs() > delta.abs() {
            return;
        }
        if let Some(el) = viewport.get_untracked() {
            let _ = el.set_pointer_capture(p.id);
        }
        distance.set(delta);
    };
    let end = move |e: PointerEvent| {
        let Some(p) = drag.get_untracked().filter(|p| p.id == e.pointer_id()) else {
            return;
        };
        drag.set(None);
        distance.set(0.);
        let (main, cross) = coords(&e);
        let delta = main - p.start;
        if delta.abs() >= drag_threshold && delta.abs() > (cross - p.cross).abs() * 1.5 {
            step((delta < 0.) != p.rtl);
        }
    };
    let transform = move || {
        let x = ctrl
            .snaps
            .with(|v| v.get(selected.get()).copied().unwrap_or_default());
        let offset = distance.get() + if rtl.get() { x } else { -x };
        if vertical {
            format!("translate3d(0,{offset}px,0)")
        } else {
            format!("translate3d({offset}px,0,0)")
        }
    };
    let mut vars = String::new();
    set(&mut vars, "--carousel-height", &length(&height));
    set(&mut vars, "--carousel-control-size", &rem(control_size));
    set(
        &mut vars,
        "--carousel-controls-offset",
        &spacing(&controls_offset),
    );
    set(&mut vars, "--carousel-slide-size", &length(&slide_size));
    set(&mut vars, "--carousel-slide-gap", &spacing(&slide_gap));
    let id = id.unwrap_or_else(|| crate::theme::id("carousel"));
    let control = |forward: bool, label: String, icon: Option<ViewFnOnce>| {
        let inactive = move || !ctrl.can_scroll(forward);
        let rotation = move || {
            if vertical {
                if forward { 0 } else { 180 }
            } else if forward != rtl.get() {
                -90
            } else {
                90
            }
        };
        let icon=icon.map(ViewFnOnce::run).unwrap_or_else(||view!{<AccordionChevron attr:style=move||format!("transform:rotate({}deg);width:{};height:{};display:block",rotation(),rem(16.),rem(16.))/>}.into_any());
        view! {<button type="button" class=styles.classes("control",&join(&["mantine-focus-auto",css::CONTROL,unstyled_button::ROOT])) style=styles.css("control","")
        aria-controls=id.clone() aria-label=label aria-disabled=move||inactive().to_string() data-inactive=move||flag(inactive())
        data-type=if forward{"next"}else{"previous"} tabindex=move||if inactive(){-1}else{0}
        on:click=move|_|step(forward)>{icon}</button>}
    };
    let controls=with_controls.then(||view!{
        <div class=styles.classes("controls",css::CONTROLS) data-orientation=orientation style=styles.css("controls","")>
            {control(false,previous_label,previous_control_icon)}{control(true,next_label,next_control_icon)}
        </div>
    });
    let indicators=with_indicators.then(||{
        let class=styles.classes("indicator",&join(&["mantine-focus-auto",css::INDICATOR,unstyled_button::ROOT]));
        let style=styles.css("indicator","");
        let items=move||(0..ctrl.snaps.with(Vec::len)).map(|i|{
            let active=move||i==selected.get();
            view!{<button type="button" role="tab" class=class.clone() style=style.clone() aria-label=format!("Go to slide {}",i+1)
                data-orientation=orientation aria-selected=move||active().to_string() tabindex=move||if active(){0}else{-1}
                data-active=move||flag(active()) on:click=move|_|ctrl.scroll_to(i)
                on:mousedown=move|e|e.prevent_default()
                on:keydown=move|e|dom::navigate(&e,"[role=tablist]","[role=tab]",vertical,true,true)></button>}
        }).collect_view();
        view!{<div class=styles.classes("indicators",css::INDICATORS) style=styles.css("indicators","") role="tablist" aria-label="Slides" data-orientation=orientation>{items}</div>}
    });
    let ctx = Slides {
        orientation,
        styles: styles.clone(),
    };
    let touch = if !draggable {
        ""
    } else if vertical {
        "touch-action:pan-x pinch-zoom"
    } else {
        "touch-action:pan-y pinch-zoom"
    };
    view! {<div id=id role="region" aria-roledescription="carousel" aria-label=opt(aria_label) data-orientation=orientation
        data-include-gap-in-size=flag(include_gap_in_size) class=styles.classes("root",css::ROOT) style=styles.css("root",&vars) on:keydown=key>
        {with_live_region.then(||view!{<VisuallyHidden attr:role="status" attr:aria-live="polite" attr:aria-atomic="true">
            {move||{let n=ctrl.snaps.with(Vec::len);(n>0).then(||format!("Slide {} of {n}",selected.get()+1))}}
        </VisuallyHidden>})}
        {controls}
        <div node_ref=viewport class=styles.classes("viewport",css::VIEWPORT) style=styles.css("viewport",touch) data-type=kind
            on:pointerdown=down on:pointermove=moved on:pointerup=end on:pointercancel=move|_|{drag.set(None);distance.set(0.);}>
            <div node_ref=container class=styles.classes("container",css::CONTAINER) data-orientation=orientation
                style=styles.css("container","") style:transform=transform
                style:transition=move||if drag.get().is_some(){"none".to_string()}else{format!("transform {duration}ms ease")}>
                <Provider value=ctx>{children()}</Provider>
            </div>
        </div>
        {indicators}
    </div>}
}
