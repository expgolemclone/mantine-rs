use crate::{
    classes::{angle_slider as angle, compare_slider as cmp, rating as rate, slider as sl},
    dom::{self, Drag},
    theme::*,
};
use leptos::prelude::*;
use web_sys::KeyboardEvent;

#[derive(Debug, Clone, PartialEq)]
pub struct SliderMark {
    pub value: f64,
    pub label: String,
}
impl SliderMark {
    pub fn new(value: f64, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
        }
    }
}
impl From<f64> for SliderMark {
    fn from(value: f64) -> Self {
        Self::new(value, "")
    }
}

#[derive(Clone, Copy)]
struct Scale {
    min: f64,
    max: f64,
    step: f64,
    large_step: f64,
    precision: usize,
    marks: StoredValue<Vec<SliderMark>>,
    restrict: bool,
}
fn digits(value: f64) -> usize {
    value
        .to_string()
        .split_once('.')
        .map_or(0, |(_, s)| s.len())
}
impl Scale {
    fn new(
        min: f64,
        max: f64,
        step: f64,
        large_step: Option<f64>,
        precision: Option<usize>,
        mut marks: Vec<SliderMark>,
        restrict: bool,
    ) -> Self {
        let max = max.max(min);
        let step = if step > 0. { step } else { 1. };
        let large_step = large_step.unwrap_or(step * 10.);
        let precision = precision
            .unwrap_or_else(|| digits(step).max(digits(min)))
            .min(15);
        marks.retain(|m| (min..=max).contains(&m.value));
        marks.sort_by(|a, b| a.value.total_cmp(&b.value));
        Self {
            min,
            max,
            step,
            large_step,
            precision,
            restrict: restrict && !marks.is_empty(),
            marks: StoredValue::new(marks),
        }
    }
    fn percent(self, v: f64) -> f64 {
        if self.max == self.min {
            return 0.;
        }
        ((v - self.min) / (self.max - self.min) * 100.).clamp(0., 100.)
    }
    fn snap(self, value: f64) -> f64 {
        if self.restrict {
            self.marks.with_value(|m| {
                m.iter()
                    .min_by(|a, b| (a.value - value).abs().total_cmp(&(b.value - value).abs()))
                    .unwrap()
                    .value
            })
        } else if value >= self.max {
            self.max
        } else {
            let round = 10f64.powi(self.precision as i32);
            let stepped = self.min + ((value - self.min) / self.step).round() * self.step;
            ((stepped * round).round() / round).clamp(self.min, self.max)
        }
    }
    fn key(self, e: &KeyboardEvent, value: f64, radial: bool) -> Option<f64> {
        let rtl = dom::rtl(&event_target::<web_sys::Element>(e));
        let dir = match e.key().as_str() {
            "Home" => return Some(self.snap(self.min)),
            "End" => return Some(self.snap(if radial { 359. } else { self.max })),
            "ArrowRight" => {
                if rtl && !radial {
                    -1
                } else {
                    1
                }
            }
            "ArrowLeft" => {
                if rtl && !radial {
                    1
                } else {
                    -1
                }
            }
            "ArrowUp" => 1,
            "ArrowDown" => -1,
            "PageUp" => 2,
            "PageDown" => -2,
            _ => return None,
        };
        if self.restrict {
            return self.marks.with_value(|marks| {
                if dir > 0 {
                    marks
                        .iter()
                        .find(|m| m.value > value)
                        .or_else(|| if radial { marks.first() } else { marks.last() })
                } else {
                    marks
                        .iter()
                        .rev()
                        .find(|m| m.value < value)
                        .or_else(|| if radial { marks.last() } else { marks.first() })
                }
                .map(|m| m.value)
            });
        }
        let delta = if dir == 2 || dir == -2 || e.shift_key() {
            self.large_step
        } else {
            self.step
        };
        let next = value + if dir > 0 { delta } else { -delta };
        Some(if radial {
            self.snap(next.rem_euclid(360.)).rem_euclid(360.)
        } else {
            self.snap(next)
        })
    }
}

#[derive(Clone, Copy)]
enum Values {
    One {
        signal: RwSignal<f64>,
        change: Option<Callback<f64>>,
        end: Option<Callback<f64>>,
        start: f64,
    },
    Pair {
        signal: RwSignal<[f64; 2]>,
        change: Option<Callback<[f64; 2]>>,
        end: Option<Callback<[f64; 2]>>,
        minimum: f64,
        maximum: f64,
        push: bool,
    },
}

fn move_thumb(
    mut pair: [f64; 2],
    i: usize,
    value: f64,
    domain: [f64; 2],
    limits: [f64; 2],
    push: bool,
) -> [f64; 2] {
    let [min, max] = domain;
    let distance = limits[0].clamp(0., max - min);
    let maximum = limits[1].clamp(distance, max - min);
    pair[0] = pair[0].clamp(min, max - distance);
    pair[1] = pair[1].clamp(
        pair[0] + distance,
        (pair[0] + maximum).min(max).max(pair[0] + distance),
    );
    if i == 0 {
        if push {
            pair[1] = pair[1].max(value + distance).min(max);
        }
        pair[0] = value.clamp((pair[1] - maximum).max(min), (pair[1] - distance).max(min));
    } else {
        if push {
            pair[0] = pair[0].min(value - distance).max(min);
        }
        pair[1] = value.clamp((pair[0] + distance).min(max), (pair[0] + maximum).min(max));
    }
    pair
}

impl Values {
    fn get(self) -> [f64; 2] {
        match self {
            Self::One { signal, start, .. } => [start, signal.get()],
            Self::Pair { signal, .. } => signal.get(),
        }
    }
    fn set(self, scale: Scale, i: usize, v: f64) {
        match self {
            Self::One { signal, change, .. } => {
                if signal.get_untracked() != v {
                    signal.set(v);
                    if let Some(f) = change {
                        f.run(v);
                    }
                }
            }
            Self::Pair {
                signal,
                minimum,
                maximum,
                push,
                change,
                ..
            } => {
                let current = signal.get_untracked();
                let pair = move_thumb(
                    current,
                    i,
                    v,
                    [scale.min, scale.max],
                    [minimum, maximum],
                    push,
                );
                if pair != current {
                    signal.set(pair);
                    if let Some(f) = change {
                        f.run(pair);
                    }
                }
            }
        }
    }
    fn finish(self) {
        match self {
            Self::One {
                signal,
                end: Some(f),
                ..
            } => f.run(signal.get_untracked()),
            Self::Pair {
                signal,
                end: Some(f),
                ..
            } => f.run(signal.get_untracked()),
            _ => {}
        }
    }
}

struct Track {
    size: String,
    radius: String,
    color: String,
    thumb_size: String,
    name: String,
    labels: [String; 2],
    vertical: bool,
    inverted: bool,
    label_always_on: bool,
    show_label_on_hover: bool,
    disabled: Signal<bool>,
    label: Option<Callback<f64, String>>,
    styles: Styles,
}
impl Track {
    fn render(self, scale: Scale, values: Values) -> AnyView {
        let Self {
            size,
            color,
            radius,
            thumb_size,
            name,
            labels,
            vertical,
            inverted,
            label_always_on,
            show_label_on_hover,
            disabled,
            label,
            styles,
        } = self;
        let pair = matches!(values, Values::Pair { .. });
        let offset = usize::from(!pair);
        let styles = styles.resolve(if pair { "RangeSlider" } else { "Slider" });
        let class = |part: &str, base: &str| {
            styles.classes(
                part,
                &if pair {
                    base.replace("mantine-Slider-", "mantine-RangeSlider-")
                } else {
                    base.to_owned()
                },
            )
        };
        let mut vars = String::new();
        set(&mut vars, "--slider-size", &size_var("slider-size", &size));
        set(&mut vars, "--slider-radius", &crate::radius(&radius));
        set(&mut vars, "--slider-color", &crate::color(&color));
        set(
            &mut vars,
            "--slider-thumb-size",
            &if thumb_size.is_empty() {
                "calc(var(--slider-size) * 2)".into()
            } else {
                length(&thumb_size)
            },
        );
        let root = NodeRef::new();
        let selected = RwSignal::new(offset);
        let hovered = RwSignal::new(false);
        let focused = RwSignal::new(None::<usize>);
        let orientation = if vertical { "vertical" } else { "horizontal" };
        let handles = [
            NodeRef::<leptos::html::Div>::new(),
            NodeRef::<leptos::html::Div>::new(),
        ];
        let drag = Drag::new(
            disabled,
            move |p| {
                let raw = scale.min + p.ratio(vertical) * (scale.max - scale.min);
                let value = scale.snap(raw);
                p.focus_on_start(root);
                if pair && p.start {
                    let [a, b] = untrack(move || values.get());
                    selected.set(usize::from((a - value).abs() > (b - value).abs()));
                }
                values.set(scale, selected.get_untracked(), value);
            },
            Some(Callback::new(move |_| values.finish())),
        );
        let key = move |e: KeyboardEvent| {
            let i = focused
                .get_untracked()
                .unwrap_or_else(|| selected.get_untracked());
            if !disabled.get_untracked()
                && let Some(v) = scale.key(&e, untrack(move || values.get()[i]), false)
            {
                e.prevent_default();
                e.stop_propagation();
                if let Some(el) = handles[i].get_untracked() {
                    dom::focus(&el);
                }
                values.set(scale, i, v);
                values.finish();
            }
        };
        let unavailable = move || flag(disabled.get());
        let thumbs=(offset..2).map(|i|{
            let dragging=move||drag.active.get().is_some()&&selected.get()==i;
            let visible=move||label_always_on||!disabled.get()&&(dragging()||focused.get()==Some(i)||show_label_on_hover&&hovered.get());
            let label_class=class("label",sl::LABEL);
            let label_css=styles.css("label","");
            let show=move||visible().then(||view!{
                <div class=label_class.clone() style=label_css.clone()>{move||{let v=values.get()[i];label.map_or_else(||v.to_string(),|f|f.run(v))}}</div>
            });
            view!{<div node_ref=handles[i] class=class("thumb",&join(&["mantine-focus-auto",sl::THUMB])) role="slider"
                style=styles.css("thumb","") style:--slider-thumb-offset=move||format!("{}%",scale.percent(values.get()[i]))
                tabindex=move||if disabled.get(){-1}else{0} aria-label=labels[i].clone()
                aria-valuemin=scale.min aria-valuemax=scale.max aria-valuenow=move||values.get()[i]
                aria-orientation=orientation aria-disabled=move||disabled.get().to_string() data-disabled=unavailable
                data-size=pair.then(||size.clone()) data-dragging=move||flag(dragging())
                on:focus=move|_|focused.set(Some(i)) on:blur=move|_|focused.set(None)>
                {show}
            </div>}
        }).collect_view();
        let marks=scale.marks.get_value().into_iter().map(|m|{
            let filled=move||{
                let [a,b]=values.get();
                flag((m.value>=a.min(b)&&m.value<=a.max(b))!=inverted)
            };
            view!{<div class=class("markWrapper",sl::MARK_WRAPPER) style=styles.css("markWrapper","") style:--mark-offset=format!("{}%",scale.percent(m.value))>
                <div class=class("mark",sl::MARK) style=styles.css("mark","") data-filled=filled data-disabled=unavailable></div>
                {opt(m.label).map(|s|view!{<div class=class("markLabel",sl::MARK_LABEL) style=styles.css("markLabel","")>{s}</div>})}
            </div>}
        }).collect_view();
        let inputs=(offset..2).map(|i|{
            let key=if !pair||name.is_empty(){name.clone()}else{format!("{}_{}",name,if i==0{"from"}else{"to"})};
            view!{<input type="hidden" name=opt(key) value=move||values.get()[i] disabled=move||disabled.get()/>}
        }).collect_view();
        let bar = move || values.get().map(|v| scale.percent(v));
        view!{<div class=class("root",sl::ROOT) style=styles.css("root",&vars) data-size=size
            node_ref=root data-orientation=orientation tabindex="-1" on:keydown=key>
            <div class=class("trackContainer",sl::TRACK_CONTAINER) style=styles.css("trackContainer","") data-disabled=unavailable
                node_ref=drag.node on:pointerenter=move|_|hovered.set(true) on:pointerleave=move|_|hovered.set(false)
                on:pointerdown=move|e|drag.down(e) on:pointermove=move|e|drag.moved(e,false)
                on:pointerup=move|e|drag.end(e) on:pointercancel=move|e|drag.end(e) on:lostpointercapture=move|e|drag.end(e)>
                <div class=class("track",sl::TRACK) style=styles.css("track","") data-disabled=unavailable data-inverted=flag(inverted)>
                    <div class=class("bar",sl::BAR) data-disabled=unavailable data-inverted=flag(inverted) style=styles.css("bar","")
                        style:--slider-bar-width=move||{let [a,b]=bar();format!("calc({}% + 2 * var(--slider-size))",(b-a).abs())}
                        style:--slider-bar-offset=move||{let [a,b]=bar();format!("calc({}% - var(--slider-size))",a.min(b))}></div>
                    {thumbs}<div>{marks}</div>
                </div>
            </div>
            {inputs}
        </div>}.into_any()
    }
}

#[component]
pub fn Slider(
    #[prop(optional)] value: Option<RwSignal<f64>>,
    #[prop(optional)] default_value: Option<f64>,
    #[prop(optional)] on_change: Option<Callback<f64>>,
    #[prop(optional)] on_change_end: Option<Callback<f64>>,
    #[prop(default = 0.)] min: f64,
    #[prop(default = 100.)] max: f64,
    #[prop(default = 1.)] step: f64,
    #[prop(optional)] large_step: Option<f64>,
    #[prop(optional)] precision: Option<usize>,
    #[prop(optional)] start_point_value: Option<f64>,
    #[prop(optional)] marks: Vec<SliderMark>,
    #[prop(optional)] restrict_to_marks: bool,
    #[prop(optional)] vertical: bool,
    #[prop(optional)] inverted: bool,
    #[prop(default="md".into(),into)] size: String,
    #[prop(default="xl".into(),into)] radius: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] thumb_size: String,
    #[prop(optional, into)] thumb_label: String,
    #[prop(optional)] label: Option<Callback<f64, String>>,
    #[prop(optional)] label_always_on: bool,
    #[prop(default = true)] show_label_on_hover: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let scale = Scale::new(
        min,
        max,
        step,
        large_step,
        precision,
        marks,
        restrict_to_marks,
    );
    let signal = value.unwrap_or_else(|| RwSignal::new(scale.snap(default_value.unwrap_or(0.))));
    let values = Values::One {
        signal,
        change: on_change,
        end: on_change_end,
        start: start_point_value.filter(|_| !inverted).unwrap_or(min),
    };
    Track {
        size,
        radius,
        color,
        thumb_size,
        name,
        labels: [String::new(), thumb_label],
        vertical,
        inverted,
        label_always_on,
        show_label_on_hover,
        disabled,
        label,
        styles,
    }
    .render(scale, values)
}

#[component]
pub fn RangeSlider(
    #[prop(optional)] value: Option<RwSignal<[f64; 2]>>,
    #[prop(optional)] default_value: Option<[f64; 2]>,
    #[prop(optional)] on_change: Option<Callback<[f64; 2]>>,
    #[prop(optional)] on_change_end: Option<Callback<[f64; 2]>>,
    #[prop(default = 0.)] min: f64,
    #[prop(default = 100.)] max: f64,
    #[prop(default = 1.)] step: f64,
    #[prop(default = 10.)] min_range: f64,
    #[prop(default=f64::INFINITY)] max_range: f64,
    #[prop(default = true)] push_on_overlap: bool,
    #[prop(optional)] large_step: Option<f64>,
    #[prop(optional)] precision: Option<usize>,
    #[prop(optional)] marks: Vec<SliderMark>,
    #[prop(optional)] restrict_to_marks: bool,
    #[prop(optional)] vertical: bool,
    #[prop(optional)] inverted: bool,
    #[prop(default="md".into(),into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] thumb_size: String,
    #[prop(default="From".into(),into)] thumb_from_label: String,
    #[prop(default="To".into(),into)] thumb_to_label: String,
    #[prop(optional)] label: Option<Callback<f64, String>>,
    #[prop(optional)] label_always_on: bool,
    #[prop(default = true)] show_label_on_hover: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let scale = Scale::new(
        min,
        max,
        step,
        large_step,
        precision,
        marks,
        restrict_to_marks,
    );
    let signal = value.unwrap_or_else(|| {
        let pair = default_value
            .unwrap_or([min, scale.max])
            .map(|v| scale.snap(v));
        RwSignal::new(move_thumb(
            pair,
            1,
            pair[1],
            [min, scale.max],
            [min_range, max_range],
            false,
        ))
    });
    let values = Values::Pair {
        signal,
        change: on_change,
        end: on_change_end,
        minimum: min_range,
        maximum: max_range,
        push: push_on_overlap,
    };
    Track {
        size,
        radius,
        color,
        thumb_size,
        name,
        labels: [thumb_from_label, thumb_to_label],
        vertical,
        inverted,
        label_always_on,
        show_label_on_hover,
        disabled,
        label,
        styles,
    }
    .render(scale, values)
}

#[component]
pub fn AngleSlider(
    #[prop(optional)] value: Option<RwSignal<f64>>,
    #[prop(default = 0.)] default_value: f64,
    #[prop(default = 1.)] step: f64,
    #[prop(optional)] on_change: Option<Callback<f64>>,
    #[prop(optional)] on_change_end: Option<Callback<f64>>,
    #[prop(optional)] marks: Vec<SliderMark>,
    #[prop(optional)] restrict_to_marks: bool,
    #[prop(default = true)] with_label: bool,
    #[prop(optional)] format_label: Option<Callback<f64, String>>,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] thumb_size: String,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let scale = Scale::new(0., 360., step, None, None, marks, restrict_to_marks);
    let value = value.unwrap_or_else(|| RwSignal::new(scale.snap(default_value)));
    let update = move |v| {
        if value.get_untracked() != v {
            value.set(v);
            if let Some(f) = on_change {
                f.run(v);
            }
        }
    };
    let finish = move || {
        if let Some(f) = on_change_end {
            f.run(value.get_untracked());
        }
    };
    let drag = Drag::new(
        disabled,
        move |p| update(scale.snap(p.angle()).rem_euclid(360.)),
        Some(Callback::new(move |_| finish())),
    );
    let mut vars = String::from("touch-action:none;");
    set(&mut vars, "--slider-size", &length(&size));
    set(&mut vars, "--thumb-size", &length(&thumb_size));
    let styles = styles.resolve("AngleSlider");
    let marks = scale.marks.get_value();
    let marks=(!marks.is_empty()).then(||view!{<div class=styles.classes("marks",angle::MARKS) style=styles.css("marks","")>
        {marks.into_iter().map(|m|view!{<div class=styles.classes("mark",angle::MARK) style=styles.css("mark","")
            data-label=opt(m.label) style:--angle=format!("{}deg",m.value)></div>}).collect_view()}
    </div>});
    view! {<div node_ref=drag.node class=styles.classes("root",&join(&["mantine-focus-auto",angle::ROOT])) style=styles.css("root",&vars)
        on:pointerdown=move|e|drag.down(e) on:pointermove=move|e|drag.moved(e,false)
        on:pointerup=move|e|drag.end(e) on:lostpointercapture=move|e|drag.end(e)>
        {marks}
        {with_label.then(||view!{<div class=styles.classes("label",angle::LABEL) style=styles.css("label","")>
            {move||format_label.map_or_else(||value.get().to_string(),|f|f.run(value.get()))}</div>})}
        <div class=styles.classes("thumb",angle::THUMB) style=styles.css("thumb","")
            role="slider" aria-valuemin="0" aria-valuemax="360" aria-valuenow=move||value.get()
            aria-label=opt(aria_label) aria-disabled=move||disabled.get().to_string() tabindex=move||if disabled.get(){-1}else{0}
            on:keydown=move|e|if !disabled.get_untracked()&&let Some(v)=scale.key(&e,value.get_untracked(),true){
                e.prevent_default();update(v);finish();
            } style:transform=move||format!("rotate({}deg)",value.get())></div>
        <input type="hidden" name=opt(name) value=move||value.get()/>
    </div>}
}

#[component]
pub fn CompareSlider(
    #[prop(into)] before: ViewFnOnce,
    #[prop(into)] after: ViewFnOnce,
    #[prop(optional, into)] handle: Option<ViewFnOnce>,
    #[prop(optional)] position: Option<RwSignal<f64>>,
    #[prop(default = 50.)] default_position: f64,
    #[prop(optional)] on_position_change: Option<Callback<f64>>,
    #[prop(default = 5.)] keyboard_step: f64,
    #[prop(optional)] vertical: bool,
    #[prop(default = true)] with_handle: bool,
    #[prop(optional)] change_position_on_hover: bool,
    #[prop(optional, into)] handle_size: String,
    #[prop(optional, into)] divider_color: String,
    #[prop(optional, into)] divider_width: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] transition_duration: u32,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let position = position.unwrap_or_else(|| RwSignal::new(default_position.clamp(0., 100.)));
    let update = move |v: f64| {
        let v = v.clamp(0., 100.);
        position.set(v);
        if let Some(f) = on_position_change {
            f.run(v);
        }
    };
    let handle_ref = NodeRef::new();
    let drag = Drag::new(
        disabled,
        move |p| {
            p.focus_on_start(handle_ref);
            update(if vertical { p.y() } else { p.x() } * 100.);
        },
        None,
    );
    let key = move |e: KeyboardEvent| {
        if disabled.get_untracked() {
            return;
        }
        let current = position.get_untracked();
        let down_step = if vertical {
            keyboard_step
        } else {
            -keyboard_step
        };
        let next = match e.key().as_str() {
            "Home" => 0.,
            "End" => 100.,
            "ArrowLeft" => current - keyboard_step,
            "ArrowRight" => current + keyboard_step,
            "ArrowUp" => current - down_step,
            "ArrowDown" => current + down_step,
            _ => return,
        };
        e.prevent_default();
        update(next);
    };
    let duration = move || {
        if change_position_on_hover || drag.active.get().is_some() {
            0
        } else {
            transition_duration
        }
    };
    let orientation = if vertical { "vertical" } else { "horizontal" };
    let styles = styles.resolve("CompareSlider");
    let mut vars = String::new();
    set(&mut vars, "--compare-handle-size", &length(&handle_size));
    set(&mut vars, "--compare-divider-color", &color(&divider_color));
    set(
        &mut vars,
        "--compare-divider-width",
        &length(&divider_width),
    );
    let custom = flag(handle.is_some());
    let icon=handle.map(|f|f.run()).unwrap_or_else(||{
        let left="9 6 3 12 9 18";let right="15 6 21 12 15 18";
        view!{<svg data-compare-handle-icon="true" viewBox="0 0 24 24" width="60%" height="60%" fill="none"
            stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points=left/><polyline points=right/>
        </svg>}.into_any()
    });
    view! {<div class=styles.classes("root",cmp::ROOT) style=styles.css("root",&vars) data-orientation=orientation
        node_ref=drag.node data-disabled=move||flag(disabled.get()) style:--compare-position=move||format!("{}%",position.get())
        style:--compare-transition-duration=move||format!("{}ms",duration())
        on:pointerdown=move|e|drag.down(e) on:pointermove=move|e|drag.moved(e,change_position_on_hover)
        on:pointerup=move|e|drag.end(e) on:pointercancel=move|e|drag.end(e) on:lostpointercapture=move|e|drag.end(e)>
        <div class=styles.classes("after",cmp::AFTER) style=styles.css("after","")>{after.run()}</div>
        <div class=styles.classes("before",cmp::BEFORE) style=styles.css("before","")>{before.run()}</div>
        <div class=styles.classes("divider",cmp::DIVIDER) style=styles.css("divider","")>
            <div node_ref=handle_ref class=styles.classes("handle",&join(&["mantine-focus-auto",cmp::HANDLE])) style=styles.css("handle","") data-custom=custom
                role="slider" aria-orientation=orientation data-hidden=flag(!with_handle) aria-disabled=move||flag(disabled.get())
                aria-label=opt(aria_label) tabindex=move||if disabled.get(){-1}else{0}
                aria-valuemin="0" aria-valuemax="100" aria-valuenow=move||position.get().round()
                aria-valuetext=move||format!("{}%",position.get().round()) on:keydown=key>{icon}</div>
        </div>
    </div>}
}

#[component]
pub fn Rating(
    #[prop(optional)] value: Option<RwSignal<f64>>,
    #[prop(default = 0.)] default_value: f64,
    #[prop(optional)] on_change: Option<Callback<f64>>,
    #[prop(optional)] on_hover: Option<Callback<f64>>,
    #[prop(default = 5)] count: usize,
    #[prop(default = 1)] fractions: usize,
    #[prop(optional)] allow_clear: bool,
    #[prop(optional)] readonly: bool,
    #[prop(optional)] highlight_selected_only: bool,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="yellow".into(),into)] color: String,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] symbol: Option<Callback<(f64, bool), AnyView>>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let fractions = fractions.max(1);
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let hover = RwSignal::new(None::<f64>);
    let shown = move || hover.get().unwrap_or_else(|| value.get());
    let name = if name.is_empty() { id("rating") } else { name };
    let prefix = id("stars");
    let mut vars = String::new();
    set(&mut vars, "--rating-size", &size_var("rating-size", &size));
    set(&mut vars, "--rating-color", &crate::color(&color));
    let stars=(0..count).map(|i|{
        let choices=(usize::from(i!=0)..=fractions).map(|j|{
            let n=i as f64+j as f64/fractions as f64;
            let checked=move||((value.get()*fractions as f64).round()/fractions as f64-n).abs()<1e-8;
            let full=move||if highlight_selected_only{(shown()-n).abs()<1e-8}else{shown()>=n};
            let id=format!("{prefix}-{i}-{j}");
            let cut=100.-j as f64/fractions as f64*100.;
            let selected=move||{
                if readonly||disabled.get_untracked(){return;}
                let next=if allow_clear&&value.get_untracked()==n{0.}else{n};
                value.set(next);
                if let Some(f)=on_change{f.run(next);}
            };
            let shape=if let Some(f)=symbol{(move||f.run((n,full()))).into_any()}else{
                let path="M12 17.75l-6.172 3.245l1.179 -6.873l-5 -4.867l6.9 -1l3.086 -6.253l3.086 6.253l6.9 1l-5 4.867l1.179 6.873z";
                view!{<svg viewBox="0 0 24 24" stroke-linecap="round" stroke-linejoin="round" fill="none"
                    class=rate::STAR_SYMBOL data-filled=move||flag(full())><path d=path/></svg>}.into_any()
            };
            view!{
                {(!readonly).then(||view!{<input type="radio" id=id.clone() class=rate::INPUT name=name.clone()
                    disabled=move||disabled.get() value=n aria-label=n.to_string() prop:checked=checked data-active=move||flag(checked())
                    on:click=move|e|{selected();if value.get_untracked()!=n{event_target::<web_sys::HtmlInputElement>(&e).set_checked(false);}}/>})}
                <label class=rate::LABEL for=id data-read-only=flag(readonly)
                    style:--rating-item-z-index=(j<fractions).then(||(fractions-j).to_string())
                    style:clip-path=(j<fractions).then(||format!("inset(0 {cut}% 0 0)"))
                    on:pointerenter=move|_|if !readonly&&!disabled.get_untracked(){hover.set(Some(n));if let Some(f)=on_hover{f.run(n);}}>
                    <div class=rate::SYMBOL_BODY style:--rating-symbol-clip-path=(j<fractions).then(||format!("inset(0 {cut}% 0 0)"))>{shape}</div>
                </label>
            }
        }).collect_view();
        view!{<div class=rate::SYMBOL_GROUP data-active=move||flag(hover.get().is_some_and(|v|v.ceil()==(i+1) as f64))>{choices}</div>}
    }).collect_view();
    view! {<div class=styles.classes("root",rate::ROOT) style=styles.css("root",&vars) data-size=size id=prefix
    role=if readonly{"img"}else{"radiogroup"} aria-label=move||readonly.then(||format!("{} / {count}",value.get()))
    on:pointerleave=move|_|{hover.set(None);if let Some(f)=on_hover{f.run(-1.);}}>{stars}</div>}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moving_handles_respects_distances_and_domain() {
        for push in [false, true] {
            for i in 0..2 {
                for step in -20..130 {
                    let [a, b] =
                        move_thumb([30., 55.], i, f64::from(step), [0., 100.], [12., 38.], push);
                    assert!(a >= 0. && b <= 100. && (12.0..=38.0).contains(&(b - a)));
                    if !push {
                        assert_eq!([a, b][1 - i], [30., 55.][1 - i]);
                    }
                }
            }
        }
    }
}
