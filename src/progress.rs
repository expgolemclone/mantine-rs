use crate::{
    classes::{progress as css, ring_progress as ring, semi_circle_progress as semi},
    theme::*,
};
use leptos::{context::Provider, prelude::*};
use std::f64::consts::PI;

#[derive(Clone, Default)]
struct ProgressContext {
    styles: Styles,
    auto_contrast: Option<bool>,
}

#[component]
pub fn ProgressRoot(
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] vertical: bool,
    #[prop(optional)] transition_duration: Option<u32>,
    #[prop(optional)] auto_contrast: Option<bool>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let ctx = ProgressContext {
        styles,
        auto_contrast,
    };
    let styles = ctx.styles.clone().resolve("Progress");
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
    data-orientation=vertical.then_some("vertical") data-size=opt(size)>
        <Provider value=ctx>{children()}</Provider>
    </div>}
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
    let ctx = use_context::<ProgressContext>().unwrap_or_default();
    let styles = styles.inherit(&ctx.styles).resolve("Progress");
    let theme = use_theme();
    let color = if color.is_empty() {
        &theme.primary_color
    } else {
        &color
    };
    let mut vars = format!("--progress-section-color:{}", theme.resolve_color(color));
    if ctx.auto_contrast.unwrap_or(theme.auto_contrast) {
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
pub fn ProgressLabel(#[prop(optional)] styles: Styles, children: Children) -> impl IntoView {
    let ctx = use_context::<ProgressContext>().unwrap_or_default();
    let styles = styles.inherit(&ctx.styles).resolve("Progress");
    view! {<div class=styles.classes("label",css::LABEL) style=styles.css("label","")>{children()}</div>}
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
    view! {<ProgressRoot size radius vertical styles>
        <ProgressSection value color aria_label striped animated/>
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
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let styles = styles.resolve("RingProgress");
    let center = size / 2.;
    let style = format!(
        "--rp-size:{};--rp-label-offset:{};--rp-transition-duration:{transition_duration}ms",
        rem(size),
        rem(thickness * 2.)
    );
    let thickness = (if thickness == 0. { 12. } else { thickness }).min(size / 4.);
    let r = (size * 0.9 / 2. - thickness).max(0.);
    let len = 2. * PI * r;
    let theme = use_theme();
    let curve = styles.clone();
    let circle = move |val: f64, offset: f64, paint: &str, base: bool, rounded: bool| {
        let unit = len / 100.;
        let dash = format!("{}, {}", val * unit, (100. - val) * unit);
        let mut vars = String::new();
        set(&mut vars, "--curve-color", &theme.resolve_color(paint));
        let caps = if rounded { "round" } else { "butt" };
        view! {<circle class=curve.classes("curve",ring::CURVE) fill="none" stroke-linecap=caps stroke-width=thickness
        cx=center cy=center r=r transform=base.then(||format!("scale(1, -1) translate(0, -{size})"))
        style=curve.css("curve",&vars) stroke-dasharray=dash stroke-dashoffset=offset/>}
    };
    let curves = move || {
        let sections = sections.get();
        let mut used = 0.;
        let mut arcs = Vec::with_capacity(sections.len());
        for (i, section) in sections.iter().enumerate() {
            let value = section.value.clamp(0., 100. - used);
            let rounded = round_caps && (i == 0 || i + 1 == sections.len());
            arcs.push(circle(
                value,
                len * (1. - used / 100.),
                &section.color,
                false,
                rounded,
            ));
            used += value;
        }
        // Paint the middle sections over the rounded ends at internal joins.
        if arcs.len() > 2 {
            arcs[1..].rotate_right(1);
        }
        (circle(100. - used, 0., &root_color, true, false), arcs)
    };
    view! {<div class=styles.classes("root",ring::ROOT) style=styles.css("root",&style)>
        <svg class=styles.classes("svg",ring::SVG) viewBox=format!("0 0 {size} {size}")
            style=styles.css("svg",&format!("--rp-start-angle:{start_angle}deg"))>{curves}</svg>
        {children.map(|v|view!{<div class=styles.classes("label",ring::LABEL) style=styles.css("label","")>{v()}</div>})}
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
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let styles = styles.resolve("SemiCircleProgress");
    let center = size / 2.;
    let r = (center - thickness).max(0.);
    let len = PI * r;
    let mut vars = format!(
        "--scp-thickness:{};--scp-transition-duration:{transition_duration}ms;",
        rem(thickness),
    );
    let rotation = match (down, clockwise) {
        (true, true) => "rotate(180deg) rotateY(180deg)",
        (true, false) => "rotate(180deg)",
        (false, false) => "rotateY(180deg)",
        (false, true) => "",
    };
    set(&mut vars, "--scp-rotation", rotation);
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
    view! {<div class=styles.classes("root",semi::ROOT) style=styles.css("root",&vars)>
        {children.map(|v|view!{<div class=styles.classes("label",semi::LABEL) style=styles.css("label","")
            data-position=label_position data-orientation=if down{"down"}else{"up"}>{v()}</div>})}
        <svg width=size height=center viewBox=format!("0 0 {size} {center}") class=styles.classes("svg",semi::SVG) style=styles.css("svg","")>
            <circle cx=center cy=center r=r fill="none" stroke="var(--scp-empty-segment-color)" stroke-width=thickness
                stroke-dasharray=len stroke-dashoffset=len class=styles.classes("emptySegment","mantine-SemiCircleProgress-emptySegment")
                style=styles.css("emptySegment","")/>
            <circle cx=center cy=center r=r fill="none" stroke="var(--scp-filled-segment-color)" stroke-width=thickness
                stroke-dasharray=len stroke-dashoffset=move||len*value.get().clamp(0.,100.)/100.
                stroke-opacity=move||(value.get()<=0.).then_some("0") class=styles.classes("filledSegment",semi::FILLED_SEGMENT)
                style=styles.css("filledSegment","")/>
        </svg>
    </div>}
}
