use crate::{
    classes::{progress as css, ring_progress as ring, semi_circle_progress as semi},
    theme::*,
};
use leptos::prelude::*;
use std::f64::consts::PI;

#[component]
pub fn ProgressRoot(
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] vertical: bool,
    #[prop(optional)] transition_duration: Option<u32>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Progress");
    let mut vars = String::new();
    set(
        &mut vars,
        "--progress-size",
        &size_var("progress-size", &size),
    );
    set(&mut vars, "--progress-radius", &crate::radius(&radius));
    if let Some(ms) = transition_duration {
        set(
            &mut vars,
            "--progress-transition-duration",
            &format!("{ms}ms"),
        );
    }
    view! {<div class=styles.classes("root",css::ROOT) style=styles.css("root",&vars)
    data-orientation=vertical.then_some("vertical") data-size=opt(size)>{children()}</div>}
}

#[component]
pub fn ProgressSection(
    #[prop(into)] value: Signal<f64>,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional)] striped: bool,
    #[prop(optional)] animated: bool,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let styles = styles.resolve("Progress");
    let theme = use_theme();
    let color = if color.is_empty() {
        &theme.primary_color
    } else {
        &color
    };
    let mut vars = format!("--progress-section-color:{}", theme.resolve_color(color));
    if theme.auto_contrast {
        set(&mut vars, "--progress-label-color", &theme.contrast(color));
    }
    let style = styles.css("section", &vars);
    let percent = move || format!("{}%", value.get().clamp(0., 100.));
    view! {<div class=styles.classes("section",css::SECTION) style=style style:--progress-section-size=percent
        data-striped=flag(striped||animated) data-animated=flag(animated)
        role="progressbar" aria-label=opt(aria_label) aria-valuemin="0" aria-valuemax="100"
        aria-valuenow=move||value.get().clamp(0.,100.) aria-valuetext=percent>
        {children.map(|v|v())}
    </div>}
}

#[component]
pub fn ProgressLabel(children: Children) -> impl IntoView {
    view! {<span class=css::LABEL>{children()}</span>}
}

#[component]
pub fn Progress(
    #[prop(into)] value: Signal<f64>,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional)] vertical: bool,
    #[prop(optional)] striped: bool,
    #[prop(optional)] animated: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let section = styles.clone();
    view! {<ProgressRoot size radius vertical styles>
        <ProgressSection value color aria_label striped animated styles=section/>
    </ProgressRoot>}
}

#[derive(Debug, Clone, PartialEq)]
pub struct RingSection {
    pub value: f64,
    pub color: String,
}
impl RingSection {
    pub fn new(value: f64, color: impl Into<String>) -> Self {
        Self {
            value,
            color: color.into(),
        }
    }
}

#[component]
pub fn RingProgress(
    #[prop(into)] sections: Signal<Vec<RingSection>>,
    #[prop(default = 120.)] size: f64,
    #[prop(default = 12.)] thickness: f64,
    #[prop(default = 270.)] start_angle: f64,
    #[prop(optional)] round_caps: bool,
    #[prop(optional)] transition_duration: u32,
    #[prop(optional, into)] root_color: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let center = size / 2.;
    let r = (center - thickness * 1.5).max(0.);
    let len = 2. * PI * r;
    let style = format!(
        "--rp-size:{};--rp-label-offset:{};--rp-transition-duration:{transition_duration}ms",
        rem(size),
        rem(thickness * 2.)
    );
    let caps = if round_caps { "round" } else { "butt" };
    let theme = use_theme();
    let circle = move |val: f64, offset: f64, paint: &str, base: bool| {
        let delta = len * val / 100.;
        let style =
            (!paint.is_empty()).then(|| format!("--curve-color:{}", theme.resolve_color(paint)));
        view! {<circle class=ring::CURVE fill="none" stroke-linecap=caps stroke-width=thickness
        cx=center cy=center r=r transform=base.then(||format!("scale(1, -1) translate(0, -{size})"))
        style=style stroke-dasharray=format!("{delta}, {}",len-delta) stroke-dashoffset=offset/>}
    };
    let curves = move || {
        let sections = sections.get();
        let mut used = 0.;
        let arcs = sections
            .iter()
            .map(|s| {
                let v = s.value.clamp(0., 100. - used);
                let part = circle(v, len * (1. - used / 100.), &s.color, false);
                used += v;
                part
            })
            .collect_view();
        (circle(100. - used, 0., &root_color, true), arcs)
    };
    view! {<div class=ring::ROOT style=style>
        <svg class=ring::SVG viewBox=format!("0 0 {size} {size}") style=format!("--rp-start-angle:{start_angle}deg")>{curves}</svg>
        {children.map(|v|view!{<div class=ring::LABEL>{v()}</div>})}
    </div>}
}

#[component]
pub fn SemiCircleProgress(
    #[prop(into)] value: Signal<f64>,
    #[prop(default = 200.)] size: f64,
    #[prop(default = 12.)] thickness: f64,
    #[prop(optional)] transition_duration: u32,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] empty_color: String,
    #[prop(optional)] down: bool,
    #[prop(optional)] clockwise: bool,
    #[prop(default="bottom".into(),into)] label_position: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let center = size / 2.;
    let r = (center - thickness).max(0.);
    let len = PI * r;
    let mut vars = format!(
        "--scp-thickness:{};--scp-transition-duration:{transition_duration}ms;--scp-rotation:rotateY({}deg) rotateX({}deg);",
        rem(thickness),
        if clockwise { 0 } else { 180 },
        if down { 180 } else { 0 }
    );
    set(
        &mut vars,
        "--scp-filled-segment-color",
        &crate::color(&color),
    );
    set(
        &mut vars,
        "--scp-empty-segment-color",
        &crate::color(&empty_color),
    );
    view! {<div class=semi::ROOT style=vars>
        <svg width=size height=center viewBox=format!("0 0 {size} {center}") class=semi::SVG>
            <circle cx=center cy=center r=r fill="none" stroke="var(--scp-empty-segment-color)" stroke-width=thickness
                stroke-dasharray=len stroke-dashoffset=len class="mantine-SemiCircleProgress-emptySegment"/>
            <circle cx=center cy=center r=r fill="none" stroke="var(--scp-filled-segment-color)" stroke-width=thickness
                stroke-dasharray=len stroke-dashoffset=move||len*value.get().clamp(0.,100.)/100.
                stroke-opacity=move||(value.get()<=0.).then_some("0") class=semi::FILLED_SEGMENT/>
        </svg>
        {children.map(|v|view!{<div class=semi::LABEL data-position=label_position data-orientation=if down{"down"}else{"up"}>{v()}</div>})}
    </div>}
}
