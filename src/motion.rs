use crate::{
    classes::{marquee as mq, overflow_list, tilt as css},
    dom,
    theme::*,
};
use gloo_events::EventListener;
use leptos::{context::Provider, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::PointerEvent;

#[component]
pub fn Marquee(
    #[prop(default = 4)] repeat: usize,
    #[prop(default = 100_000)] duration: u32,
    #[prop(default = "horizontal")] orientation: &'static str,
    #[prop(optional, into)] gap: String,
    #[prop(optional)] reverse: bool,
    #[prop(optional)] pause_on_hover: bool,
    #[prop(optional, into)] paused: Signal<bool>,
    #[prop(default = true)] fade_edges: bool,
    #[prop(optional, into)] fade_edge_color: String,
    #[prop(optional, into)] fade_edge_size: String,
    #[prop(optional)] styles: Styles,
    children: ChildrenFn,
) -> impl IntoView {
    let styles = styles.resolve("Marquee");
    let repeat = repeat.max(1);
    let mut vars = format!("--marquee-duration:{duration}ms;--marquee-repeat:{repeat};");
    set(&mut vars, "--marquee-gap", &spacing(&gap));
    set(&mut vars, "--marquee-fade-color", &fade_edge_color);
    set(&mut vars, "--marquee-fade-size", &length(&fade_edge_size));
    let groups=(0..repeat).map(|i|view!{
        <div class=styles.classes("group",mq::GROUP) style=styles.css("group","") aria-hidden=flag(i>0) inert={i>0}>{children()}</div>
    }).collect_view();
    view! {<div class=styles.classes("root",mq::ROOT) style=styles.css("root",&vars) data-orientation=orientation
        data-reverse=flag(reverse) data-pause-on-hover=flag(pause_on_hover) data-fade-edges=flag(fade_edges)>
        <div class=styles.classes("content",mq::CONTENT) style=styles.css("content","")
            style:animation-play-state=move||paused.get().then_some("paused")>{groups}</div>
    </div>}
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct TiltPosition {
    pub roll: f64,
    pub tilt: f64,
}

#[derive(Clone)]
struct TiltState {
    position: RwSignal<TiltPosition>,
    duration: u32,
    reset: u32,
    styles: Styles,
}
impl TiltState {
    fn transition(&self) -> String {
        let ms = if self.position.get() == TiltPosition::default() {
            self.reset
        } else {
            self.duration
        };
        format!("transform {ms}ms ease-out")
    }
}
#[component]
pub fn Tilt(
    #[prop(default = 15.)] max_rotate: f64,
    #[prop(default = 1000.)] perspective: f64,
    #[prop(default = 150)] transition_duration: u32,
    #[prop(optional)] reset_transition_duration: Option<u32>,
    #[prop(optional)] track_window: bool,
    #[prop(default = true)] reset_on_leave: bool,
    #[prop(optional)] with_glare: bool,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] on_change: Option<Callback<TiltPosition>>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Tilt");
    let position = RwSignal::new(TiltPosition::default());
    let ctx = TiltState {
        position,
        duration: transition_duration,
        reset: reset_transition_duration.unwrap_or(transition_duration.saturating_mul(2)),
        styles: styles.clone(),
    };
    let mut vars = format!("--tilt-perspective:{};", rem(perspective));
    set(&mut vars, "--tilt-radius", &crate::radius(&radius));
    let node = NodeRef::<leptos::html::Div>::new();
    let update = move |p| {
        position.set(p);
        if let Some(f) = on_change {
            f.run(p);
        }
    };
    Effect::new(move |_| {
        let Some(root) = node.get() else { return };
        if disabled.get()
            || window()
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
                .is_some_and(|m| m.matches())
        {
            position.set(TiltPosition::default());
            return;
        }
        let target: web_sys::EventTarget = if track_window {
            window().into()
        } else {
            root.clone().into()
        };
        StoredValue::new_local(EventListener::new(&target, "pointermove", move |e| {
            let ev = e.unchecked_ref::<PointerEvent>();
            let (left, top, w, h) = if track_window {
                let doc = document().document_element().unwrap();
                (
                    0.,
                    0.,
                    f64::from(doc.client_width()),
                    f64::from(doc.client_height()),
                )
            } else {
                let r = root.get_bounding_client_rect();
                (r.left(), r.top(), r.width(), r.height())
            };
            let x = (f64::from(ev.client_x()) - left) / w.max(1.);
            let y = (f64::from(ev.client_y()) - top) / h.max(1.);
            update(TiltPosition {
                roll: (1. - 2. * y).clamp(-1., 1.),
                tilt: (2. * x - 1.).clamp(-1., 1.),
            });
        }));
        if reset_on_leave {
            StoredValue::new_local(EventListener::new(&target, "pointerleave", move |_| {
                update(TiltPosition::default())
            }));
        }
    });
    let transition = ctx.clone();
    let glare=with_glare.then(||{
        let transition=ctx.clone();
        view!{<div class=styles.classes("glare",css::GLARE) style=styles.css("glare","")
            style:--tilt-glare-transition=move||transition.transition()
            style:--tilt-glare-transform=move||{let p=position.get();format!("translate({}%,{}%)",p.tilt*28.,-p.roll*28.)}></div>}
    });
    view! {<div node_ref=node class=styles.classes("root",css::ROOT) style=styles.css("root",&vars)
        data-track-window=flag(track_window) data-glare=flag(with_glare)>
        <div class=styles.classes("content",css::CONTENT) style=styles.css("content","")
            style:transform=move||{let p=position.get();format!("rotateX({}deg) rotateY({}deg)",p.roll*max_rotate,p.tilt*max_rotate)}
            style:transition=move||transition.transition()>
            <Provider value=ctx>{children()}</Provider>{glare}
        </div>
    </div>}
}
#[component]
pub fn TiltLayer(
    #[prop(default = 1.)] depth: f64,
    #[prop(default = 20.)] shift: f64,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<TiltState>();
    let class = styles.classes("layer", &ctx.styles.classes("layer", css::LAYER));
    let css = styles.css("layer", &ctx.styles.css("layer", ""));
    let position = ctx.position;
    let offset = depth * shift;
    view! {<div class=class style=css style:transition=move||ctx.transition()
    style:transform=move||{let p=position.get();format!("translate({}px,{}px)",p.tilt*offset,-p.roll*offset)}>{children()}</div>}
}

fn fits(widths: impl Iterator<Item = f64>, width: f64, gap: f64, max_rows: usize) -> bool {
    let mut row = 1;
    let mut used = 0.;
    for w in widths {
        if used > 0. && used + gap + w > width + 0.1 {
            row += 1;
            used = 0.;
        }
        if row > max_rows || w > width + 0.1 {
            return false;
        }
        if used > 0. {
            used += gap;
        }
        used += w;
    }
    true
}

#[component]
pub fn OverflowList<T: Clone + Send + Sync + 'static>(
    #[prop(into)] data: Signal<Vec<T>>,
    render_item: Callback<(T, usize), AnyView>,
    #[prop(optional)] render_overflow: Option<Callback<Vec<T>, AnyView>>,
    #[prop(default = 1)] max_rows: usize,
    #[prop(default=usize::MAX)] max_visible_items: usize,
    #[prop(default = "end")] collapse_from: &'static str,
    #[prop(optional, into)] gap: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let styles = styles.resolve("OverflowList");
    let mut vars = String::new();
    set(&mut vars, "--ol-gap", &spacing(&gap));
    let start = collapse_from == "start";
    let node = NodeRef::<leptos::html::Div>::new();
    let visible = RwSignal::new(max_visible_items);
    let range = move |len: usize, count: usize| {
        if start {
            len - count.min(len)..len
        } else {
            0..count.min(len)
        }
    };
    let items = move || {
        let data = data.get();
        let len = data.len();
        let current = range(len, visible.get());
        let overflow = if start {
            0..current.start
        } else {
            current.end..len
        };
        let summary = (!overflow.is_empty())
            .then(|| render_overflow.map(|f| f.run(data[overflow].to_vec())))
            .flatten();
        let mut nodes = data
            .into_iter()
            .enumerate()
            .filter(|(i, _)| current.contains(i))
            .map(|(i, item)| render_item.run((item, i)))
            .collect::<Vec<_>>();
        if let Some(item) = summary {
            if start {
                nodes.insert(0, item);
            } else {
                nodes.push(item);
            }
        }
        nodes.collect_view()
    };
    let total = RwSignal::new(0.);
    Effect::new(move |_| {
        let Some(el) = node.get() else {
            return;
        };
        let current = el.clone();
        let measure = move || {
            let w = current.get_bounding_client_rect().width();
            if total.get_untracked() != w {
                total.set(w);
            }
        };
        measure();
        dom::observe(&[&el], measure);
    });
    let sizes = StoredValue::new(Vec::<f64>::new());
    Effect::new(move |_| {
        data.track();
        total.track();
        sizes.set_value(Vec::new());
        visible.set(max_visible_items);
    });
    Effect::new(move |_| {
        let Some(el) = node.get() else {
            return;
        };
        let width = total.get();
        let count = visible.get();
        let len = data.with(Vec::len);
        if width <= 0. || len == 0 {
            return;
        }
        let shown = count.min(len);
        let children = el.children();
        let summary = render_overflow.is_some() && shown < len;
        if children.length() as usize != shown + usize::from(summary) {
            return;
        }
        let size = |i| {
            children
                .item(i as u32)
                .unwrap()
                .get_bounding_client_rect()
                .width()
        };
        if count == max_visible_items {
            sizes.set_value(
                (0..shown)
                    .map(|i| size(i + usize::from(start && summary)))
                    .collect(),
            );
        }
        let gap = window()
            .get_computed_style(&el)
            .ok()
            .flatten()
            .and_then(|s| s.get_property_value("column-gap").ok())
            .and_then(|s| s.trim_end_matches("px").parse().ok())
            .unwrap_or_default();
        let extra = summary.then(|| size(if start { 0 } else { shown }));
        let n = sizes.with_value(|all| {
            let mut n = shown.min(all.len());
            while n > 0 {
                let widths = all[range(all.len(), n)].iter().copied();
                let fits = if start {
                    fits(extra.into_iter().chain(widths), width, gap, max_rows)
                } else {
                    fits(widths.chain(extra), width, gap, max_rows)
                };
                if fits {
                    break;
                }
                n -= 1;
            }
            n
        });
        if n < shown {
            visible.set(n);
        }
    });
    view! {<div node_ref=node class=styles.classes("root",overflow_list::ROOT) style=styles.css("root",&vars)>{items}</div>}
}
