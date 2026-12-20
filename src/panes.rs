use crate::{
    OptionalPortal, Paper,
    classes::{floating_window, splitter as css},
    dom,
    theme::*,
};
use gloo_events::EventListener;
use leptos::{context::Provider, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::{Element, KeyboardEvent, PointerEvent};

#[slot]
pub struct SplitterPane {
    #[prop(optional)]
    pub default_size: Option<f64>,
    #[prop(optional)]
    pub min: f64,
    #[prop(optional)]
    pub max: Option<f64>,
    #[prop(optional)]
    pub collapsible: bool,
    #[prop(optional)]
    pub collapse_threshold: Option<f64>,
    #[prop(optional)]
    pub styles: Styles,
    pub children: Children,
}

#[derive(Clone, Copy, Default)]
struct Limit {
    min: f64,
    max: f64,
    threshold: Option<f64>,
}
impl Limit {
    fn from_pane(p: &SplitterPane) -> Self {
        let min = p.min.clamp(0., 100.);
        Self {
            min,
            max: p.max.unwrap_or(100.).clamp(min, 100.),
            threshold: p
                .collapsible
                .then_some(p.collapse_threshold.unwrap_or((min * 0.5).max(2.))),
        }
    }
    fn fit(self, v: f64) -> f64 {
        if self.threshold.is_some_and(|t| v <= t) {
            0.
        } else {
            v.clamp(self.min, self.max)
        }
    }
}

fn adjust_pair(sizes: &mut [f64], limits: &[Limit], i: usize, value: f64) {
    if i + 1 >= sizes.len() || sizes.len() != limits.len() {
        return;
    }
    let total = sizes[i] + sizes[i + 1];
    let (l, r) = (limits[i], limits[i + 1]);
    let left = l.fit(value).min(total);
    let right = r.fit(total - left).min(total);
    let left = l.fit(total - right).min(total);
    if left <= l.max
        && total - left <= r.max
        && (total - left >= r.min || (r.threshold.is_some() && left == total))
    {
        sizes[i] = left;
        sizes[i + 1] = total - left;
    }
}
#[derive(Clone, Copy)]
struct SplitState {
    sizes: RwSignal<Vec<f64>>,
    original: StoredValue<Vec<f64>>,
    limits: StoredValue<Vec<Limit>>,
    on_size: Option<Callback<Vec<f64>>>,
    on_collapse: Option<Callback<(usize, bool)>>,
    on_start: Option<Callback<usize>>,
    on_end: Option<Callback<Vec<f64>>>,
}
impl SplitState {
    fn set(self, i: usize, amount: f64) {
        let mut sizes = self.sizes.get_untracked();
        let before = [sizes[i], sizes[i + 1]];
        self.limits
            .with_value(|l| adjust_pair(&mut sizes, l, i, amount));
        if before == [sizes[i], sizes[i + 1]] {
            return;
        }
        self.sizes.set(sizes.clone());
        if let Some(f) = self.on_collapse {
            for j in 0..2 {
                if (before[j] == 0.) != (sizes[i + j] == 0.) {
                    f.run((i + j, sizes[i + j] == 0.));
                }
            }
        }
        if let Some(f) = self.on_size {
            f.run(sizes);
        }
    }
    fn start(self, i: usize) {
        if let Some(f) = self.on_start {
            f.run(i);
        }
    }
    fn end(self) {
        if let Some(f) = self.on_end {
            f.run(self.sizes.get_untracked());
        }
    }
    fn reset(self, i: usize) {
        let factor = self
            .original
            .with_value(|s| s[i] / (s[i] + s[i + 1]).max(f64::EPSILON));
        self.set(i, self.sizes.with_untracked(|s| (s[i] + s[i + 1]) * factor));
        self.end();
    }
}

fn grip(vertical: bool) -> AnyView {
    let dots = [8, 14]
        .into_iter()
        .flat_map(|x| [5, 12, 19].map(move |y| (x, y)))
        .map(|(x, y)| {
            let d = if vertical {
                format!("M{y} {x}a1 1 0 1 0 0 2a1 1 0 1 0 0 -2")
            } else {
                format!("M{x} {y}a1 1 0 1 0 2 0a1 1 0 1 0 -2 0")
            };
            view! {<path d=d/>}
        })
        .collect_view();
    view!{<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
        stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{dots}</svg>}.into_any()
}

#[component]
pub fn Splitter(
    splitter_pane: Vec<SplitterPane>,
    #[prop(optional)] sizes: Option<RwSignal<Vec<f64>>>,
    #[prop(default = "horizontal")] orientation: &'static str,
    #[prop(default = 2.)] line_size: f64,
    #[prop(default = 1.)] step: f64,
    #[prop(default = 10.)] shift_step: f64,
    #[prop(default = true)] with_handle: bool,
    #[prop(optional, into)] handle_icon: Option<ViewFn>,
    #[prop(optional, into)] handle_color: String,
    #[prop(default = true)] reset_on_double_click: bool,
    #[prop(optional)] disabled_handles: Vec<usize>,
    #[prop(optional)] on_resize_start: Option<Callback<usize>>,
    #[prop(optional)] on_resize_end: Option<Callback<Vec<f64>>>,
    #[prop(optional)] on_size_change: Option<Callback<Vec<f64>>>,
    #[prop(optional)] on_collapse_change: Option<Callback<(usize, bool)>>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let styles = styles.resolve("Splitter");
    let vertical = orientation == "vertical";
    let n = splitter_pane.len();
    let free = splitter_pane
        .iter()
        .filter(|p| p.default_size.is_none())
        .count();
    let specified = splitter_pane
        .iter()
        .filter_map(|p| p.default_size)
        .sum::<f64>();
    let share = (100. - specified).max(0.) / free.max(1) as f64;
    let limits = splitter_pane
        .iter()
        .map(Limit::from_pane)
        .collect::<Vec<_>>();
    let mut initial = splitter_pane
        .iter()
        .zip(&limits)
        .map(|(p, l)| l.fit(p.default_size.unwrap_or(share)))
        .collect::<Vec<_>>();
    let sum = initial.iter().sum::<f64>();
    if sum > 0. && sum != 100. {
        for v in &mut initial {
            *v = *v * 100. / sum;
        }
    }
    let sizes = sizes.unwrap_or_else(|| RwSignal::new(initial.clone()));
    if sizes.with_untracked(Vec::len) != n {
        sizes.set(initial.clone());
    }
    let state = SplitState {
        sizes,
        original: StoredValue::new(initial),
        limits: StoredValue::new(limits),
        on_size: on_size_change,
        on_collapse: on_collapse_change,
        on_start: on_resize_start,
        on_end: on_resize_end,
    };
    let mut vars = format!("--splitter-line-size:{};", rem(line_size));
    if !handle_color.is_empty() {
        set(
            &mut vars,
            "--splitter-handle-color",
            &crate::color(&handle_color),
        );
    }
    let root = NodeRef::<leptos::html::Div>::new();
    let handle = |i: usize| {
        let disabled = disabled_handles.contains(&i);
        let node = NodeRef::<leptos::html::Div>::new();
        let point = move |e: &PointerEvent| if vertical { e.client_y() } else { e.client_x() };
        let drag = RwSignal::new(None::<(i32, i32, f64, f64)>);
        let down = move |e: PointerEvent| {
            if disabled || !e.is_primary() || e.button() != 0 {
                return;
            }
            let (Some(root), Some(node)) = (root.get_untracked(), node.get_untracked()) else {
                return;
            };
            let extent = if vertical {
                root.client_height()
            } else {
                root.client_width()
            };
            let length = (f64::from(extent) - line_size * (n.saturating_sub(1) as f64)).max(1.);
            let unit = if !vertical && dom::rtl(&root) {
                -100. / length
            } else {
                100. / length
            };
            e.prevent_default();
            let _ = node.focus();
            let _ = node.set_pointer_capture(e.pointer_id());
            drag.set(Some((
                e.pointer_id(),
                point(&e),
                sizes.with_untracked(|v| v[i]),
                unit,
            )));
            state.start(i);
        };
        let moved = move |e: PointerEvent| {
            if let Some((id, p, initial, unit)) = drag.get_untracked()
                && id == e.pointer_id()
            {
                state.set(i, initial + f64::from(point(&e) - p) * unit);
            }
        };
        let end = move |e: PointerEvent| {
            if drag.get_untracked().is_some_and(|p| p.0 == e.pointer_id()) {
                drag.set(None);
                state.end();
            }
        };
        let key = move |e: KeyboardEvent| {
            if disabled {
                return;
            }
            let rtl = !vertical && root.get_untracked().is_some_and(|el| dom::rtl(&el));
            let delta = if e.shift_key() { shift_step } else { step } * if rtl { -1. } else { 1. };
            let current = sizes.with_untracked(|v| v[i]);
            let next = match e.key().as_str() {
                "ArrowUp" if vertical => current - delta,
                "ArrowDown" if vertical => current + delta,
                "ArrowLeft" if !vertical => current - delta,
                "ArrowRight" if !vertical => current + delta,
                "Home" => 0.,
                "End" => 100.,
                "Enter" if state.limits.with_value(|l| l[i].threshold.is_some()) => {
                    if current == 0. {
                        state.original.with_value(|s| s[i])
                    } else {
                        0.
                    }
                }
                _ => return,
            };
            e.prevent_default();
            state.start(i);
            state.set(i, next);
            state.end();
        };
        let bounds = state.limits.with_value(|l| l[i]);
        let icon = with_handle.then(|| {
            view! {<div class=styles.classes("thumb",css::THUMB) style=styles.css("thumb","")
                data-orientation=orientation data-active=move||flag(drag.with(Option::is_some))>
                {handle_icon.as_ref().map(|icon|icon.run()).unwrap_or_else(||grip(vertical))}
            </div>}
        });
        view! {<div node_ref=node class=styles.classes("handle",css::HANDLE) style=styles.css("handle","") role="separator"
        data-orientation=orientation aria-orientation=orientation data-index=i aria-valuenow=move||sizes.with(|v|v[i])
        aria-valuemin=bounds.min aria-valuemax=bounds.max aria-disabled=flag(disabled) data-disabled=flag(disabled)
        tabindex=if disabled{-1}else{0} on:pointerdown=down on:pointermove=moved on:lostpointercapture=end on:pointerup=end on:keydown=key
        on:dblclick=move|_|if reset_on_double_click&&!disabled{state.reset(i);}>{icon}</div>}
    };
    let items=splitter_pane.into_iter().enumerate().map(|(i,p)|{
        let separator=(i>0).then(||handle(i-1));
        view!{{separator}<div class=p.styles.classes("pane",&styles.classes("pane",css::PANE)) style=p.styles.css("pane",&styles.css("pane",""))
            data-collapsed=move||flag(sizes.with(|v|v[i]==0.)) style:flex-basis=move||format!("{}%",sizes.with(|v|v[i]))>{(p.children)()}</div>}
    }).collect_view();
    view! {<div node_ref=root class=styles.classes("root",css::ROOT) style=styles.css("root",&vars) data-orientation=orientation>{items}</div>}
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WindowDimensions {
    pub initial_width: Option<f64>,
    pub initial_height: Option<f64>,
    pub min_width: Option<f64>,
    pub max_width: Option<f64>,
    pub min_height: Option<f64>,
    pub max_height: Option<f64>,
}
type Pair = [f64; 2];
#[derive(Clone, Copy)]
struct WindowState {
    root: NodeRef<leptos::html::Div>,
    position: RwSignal<Pair>,
    size: RwSignal<[Option<f64>; 2]>,
    dimensions: WindowDimensions,
    constrain: Option<f64>,
    move_cb: Option<Callback<Pair>>,
    size_cb: Option<Callback<Pair>>,
    resize_start: Option<Callback<()>>,
    resize_end: Option<Callback<Pair>>,
    enabled: Signal<bool>,
}
impl WindowState {
    fn viewport() -> Pair {
        let doc = document().document_element().unwrap();
        [
            f64::from(doc.client_width()),
            f64::from(doc.client_height()),
        ]
    }
    fn extent(self) -> Pair {
        self.root
            .get_untracked()
            .map(|el| {
                let r = el.get_bounding_client_rect();
                [r.width(), r.height()]
            })
            .unwrap_or_default()
    }
    fn place(self, mut xy: Pair) {
        if let Some(padding) = self.constrain {
            let bounds = Self::viewport();
            let size = self.extent();
            for i in 0..2 {
                xy[i] = xy[i].clamp(padding, (bounds[i] - size[i] - padding).max(padding));
            }
        }
        if self.position.get_untracked() != xy {
            self.position.set(xy);
            if let Some(cb) = self.move_cb {
                cb.run(xy);
            }
        }
    }
    fn resize(self, mut extent: Pair) {
        let d = self.dimensions;
        let pos = self.position.get_untracked();
        let min = [d.min_width, d.min_height];
        let max = [d.max_width, d.max_height];
        let initial = [d.initial_width, d.initial_height];
        let bounds = Self::viewport();
        let mut next = [None; 2];
        for i in 0..2 {
            if min[i].is_none() && max[i].is_none() && initial[i].is_none() {
                continue;
            }
            let low = min[i].unwrap_or(0.);
            extent[i] = extent[i].clamp(low, max[i].unwrap_or(f64::INFINITY).max(low));
            if let Some(p) = self.constrain {
                extent[i] = extent[i].min((bounds[i] - pos[i] - p).max(0.));
            }
            next[i] = Some(extent[i]);
        }
        if self.size.get_untracked() != next {
            self.size.set(next);
            if let Some(f) = self.size_cb {
                f.run(extent);
            }
        }
    }
}

#[component]
pub fn FloatingWindowResizeHandle(
    #[prop(default="Resize window".into(),into)] aria_label: String,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_context::<WindowState>();
    let handle = NodeRef::<leptos::html::Div>::new();
    let start = StoredValue::new(None::<(i32, i32, i32, Pair)>);
    let down = move |e: PointerEvent| {
        if e.button() == 0
            && e.is_primary()
            && ctx.enabled.get_untracked()
            && let Some(el) = handle.get_untracked()
        {
            e.stop_propagation();
            e.prevent_default();
            let _ = el.set_pointer_capture(e.pointer_id());
            start.set_value(Some((
                e.pointer_id(),
                e.client_x(),
                e.client_y(),
                ctx.extent(),
            )));
            if let Some(f) = ctx.resize_start {
                f.run(());
            }
        }
    };
    let moved = move |e: PointerEvent| {
        if let Some((id, x, y, [w, h])) = start.get_value()
            && id == e.pointer_id()
        {
            ctx.resize([
                w + f64::from(e.client_x() - x),
                h + f64::from(e.client_y() - y),
            ]);
        }
    };
    let end = move |e: PointerEvent| {
        if start.get_value().is_some_and(|s| s.0 == e.pointer_id()) {
            start.set_value(None);
            if let Some(f) = ctx.resize_end {
                f.run(ctx.extent());
            }
        }
    };
    let key = move |e: KeyboardEvent| {
        if !ctx.enabled.get_untracked() {
            return;
        }
        let [w, h] = ctx.extent();
        let delta = if e.shift_key() { 50. } else { 10. };
        let next = match e.key().as_str() {
            "ArrowLeft" => [w - delta, h],
            "ArrowRight" => [w + delta, h],
            "ArrowUp" => [w, h - delta],
            "ArrowDown" => [w, h + delta],
            _ => return,
        };
        e.prevent_default();
        ctx.resize(next);
        if let Some(f) = ctx.resize_end {
            f.run(next);
        }
    };
    view! {<div node_ref=handle role="separator" tabindex="0" aria-label=aria_label data-resize-handle="true"
    class=styles.classes("root","") style=styles.css("root","touch-action:none") on:keydown=key on:pointerdown=down
    on:pointermove=moved on:pointerup=end on:lostpointercapture=end>{children.map(|f|f())}</div>}
}

#[component]
pub fn FloatingWindow(
    #[prop(optional)] position: Option<RwSignal<Pair>>,
    #[prop(default=[0.,0.])] initial_position: Pair,
    #[prop(default = "both")] axis: &'static str,
    #[prop(optional)] dimensions: WindowDimensions,
    #[prop(default=true.into(),into)] enabled: Signal<bool>,
    #[prop(default = true)] constrain_to_viewport: bool,
    #[prop(default = 0.)] constrain_offset: f64,
    #[prop(default = true)] within_portal: bool,
    #[prop(default = 400)] z_index: i32,
    #[prop(optional, into)] drag_handle_selector: String,
    #[prop(default="input,textarea,button,select,a,[data-resize-handle]".into(),into)]
    exclude_drag_handle_selector: String,
    #[prop(optional)] on_position_change: Option<Callback<Pair>>,
    #[prop(optional)] on_size_change: Option<Callback<Pair>>,
    #[prop(optional)] on_drag_start: Option<Callback<()>>,
    #[prop(optional)] on_drag_end: Option<Callback<Pair>>,
    #[prop(optional)] on_resize_start: Option<Callback<()>>,
    #[prop(optional)] on_resize_end: Option<Callback<Pair>>,
    #[prop(optional, into)] padding: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] shadow: String,
    #[prop(optional)] with_border: bool,
    #[prop(optional)] styles: Styles,
    children: ChildrenFn,
) -> impl IntoView {
    let root = NodeRef::new();
    let position = position.unwrap_or_else(|| RwSignal::new(initial_position));
    let size = RwSignal::new([dimensions.initial_width, dimensions.initial_height]);
    let ctx = WindowState {
        root,
        position,
        size,
        dimensions,
        constrain: constrain_to_viewport.then_some(constrain_offset),
        move_cb: on_position_change,
        size_cb: on_size_change,
        resize_start: on_resize_start,
        resize_end: on_resize_end,
        enabled,
    };
    let drag = RwSignal::new(None::<(i32, i32, i32, Pair)>);
    let down = move |e: PointerEvent| {
        if !enabled.get_untracked() || e.button() != 0 || !e.is_primary() {
            return;
        }
        let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        let matches = |s: &str| !s.is_empty() && target.closest(s).ok().flatten().is_some();
        if matches(&exclude_drag_handle_selector)
            || (!drag_handle_selector.is_empty() && !matches(&drag_handle_selector))
        {
            return;
        }
        if let Some(el) = root.get_untracked() {
            let _ = el.set_pointer_capture(e.pointer_id());
            e.prevent_default();
            drag.set(Some((
                e.pointer_id(),
                e.client_x(),
                e.client_y(),
                position.get_untracked(),
            )));
            if let Some(f) = on_drag_start {
                f.run(());
            }
        }
    };
    let moved = move |e: PointerEvent| {
        if let Some((id, x, y, [a, b])) = drag.get_untracked()
            && id == e.pointer_id()
        {
            ctx.place([
                if axis == "y" {
                    a
                } else {
                    a + f64::from(e.client_x() - x)
                },
                if axis == "x" {
                    b
                } else {
                    b + f64::from(e.client_y() - y)
                },
            ]);
        }
    };
    let end = move |e: PointerEvent| {
        if drag.get_untracked().is_some_and(|s| s.0 == e.pointer_id()) {
            drag.set(None);
            if let Some(f) = on_drag_end {
                f.run(position.get_untracked());
            }
        }
    };
    Effect::new(move |_| {
        let Some(el) = root.get() else {
            return;
        };
        let refresh = move || {
            ctx.place(position.get_untracked());
            let [w, h] = size.get_untracked();
            let [width, height] = ctx.extent();
            ctx.resize([w.unwrap_or(width), h.unwrap_or(height)]);
        };
        refresh();
        dom::observe(&[&el], refresh);
        StoredValue::new_local(EventListener::new(&window(), "resize", move |_| refresh()));
    });
    Effect::new(move |_| {
        if let Some(el) = root.get() {
            let style = web_sys::HtmlElement::style(&el);
            let [x, y] = position.get();
            let [w, h] = size.get();
            for (name, value) in [
                ("left", Some(x)),
                ("top", Some(y)),
                ("--floating-window-width", w),
                ("--floating-window-height", h),
            ] {
                if let Some(v) = value {
                    let _ = style.set_property(name, &format!("{v}px"));
                }
            }
        }
    });
    let styles = styles.resolve("FloatingWindow");
    let paper = Styles::default()
        .class("root", styles.classes("root", floating_window::ROOT))
        .style(
            "root",
            styles.css(
                "root",
                &format!("--floating-window-z-index:{z_index};touch-action:none;"),
            ),
        );
    view! {<OptionalPortal within_portal>
        {let children=children.clone(); view!{<Paper padding=padding.clone() radius=radius.clone() shadow=shadow.clone() with_border styles=paper.clone()
            node_ref=root attr:data-dragging=move||flag(drag.with(Option::is_some))
            on:pointerdown=down.clone() on:pointermove=moved on:pointerup=end on:lostpointercapture=end>
            <Provider value=ctx>{children()}</Provider>
        </Paper>}}
    </OptionalPortal>}
}
