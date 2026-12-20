use super::{controls::control_class, values::*};
use crate::{SimpleGrid, classes as c, input::Field, theme::*};
use chrono::Timelike;
use leptos::prelude::*;

pub(super) fn same_time(a: &str, b: &str, seconds: bool) -> bool {
    parse_time(a).zip(parse_time(b)).is_some_and(|(a, b)| {
        a.hour() == b.hour() && a.minute() == b.minute() && (!seconds || a.second() == b.second())
    })
}
pub(super) fn bound(value: &str, min: &str, max: &str, seconds: bool) -> String {
    if let Some(time) = parse_time(value) {
        let t = clamp_date(parse_time(min), parse_time(max), time);
        format_time(t, false, seconds, "", "")
    } else {
        String::new()
    }
}

#[component]
pub fn TimeValue(
    #[prop(into)] value: Signal<String>,
    #[prop(default = "24h")] format: &'static str,
    #[prop(optional)] with_seconds: bool,
    #[prop(default="AM".into(),into)] am_label: String,
    #[prop(default="PM".into(),into)] pm_label: String,
) -> impl IntoView {
    move || {
        value.with(|s| {
            parse_time(s)
                .map(|t| format_time(t, format == "12h", with_seconds, &am_label, &pm_label))
        })
    }
}
#[component]
pub fn TimeInput(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] with_seconds: bool,
    #[prop(optional, into)] min_time: String,
    #[prop(optional, into)] max_time: String,
    #[prop(optional)] step: Option<f64>,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] form: String,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(optional, into)] success: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional, into)] left: Option<ViewFnOnce>,
    #[prop(optional, into)] right: Option<ViewFnOnce>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let field = Field {
        name: "TimeInput",
        id: id.unwrap_or_else(|| crate::theme::id("time")),
        label,
        description,
        required,
        error,
        success,
        size,
        radius,
        variant,
        disabled,
        styles: styles.resolve("TimeInput"),
    };
    let update = move |s: String| {
        if !value.with_untracked(|old| *old == s) {
            value.set(s.clone());
            if let Some(f) = on_change {
                f.run(s);
            }
        }
    };
    let input = view! {<input type="time" id=field.id.clone() class=field.class("input",&join(&[c::input::INPUT,c::time_input::INPUT])) style=field.styles.css("input","")
    step=step.unwrap_or(if with_seconds{1.}else{60.}) required=required disabled=move||disabled.get() readonly=move||readonly.get()
    name=opt(name) form=opt(form) data-variant=field.variant.clone() data-error=move||flag(!error.with(String::is_empty))
    aria-describedby=field.described() aria-invalid=move||flag(!error.with(String::is_empty)) prop:value=move||value.get()
    on:input=move|e|update(event_target_value(&e)) on:blur=move|e|{
        let next=bound(&event_target_value(&e),&min_time,&max_time,with_seconds);
        event_target::<web_sys::HtmlInputElement>(&e).set_value(&next);update(next);
    }/>};
    field.wrap(
        input.into_any(),
        left.map(ViewFnOnce::run),
        right.map(ViewFnOnce::run),
        false,
        false,
    )
}
#[component]
pub fn TimeGrid(
    #[prop(into)] data: Signal<Vec<String>>,
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(default = "24h")] format: &'static str,
    #[prop(optional)] with_seconds: bool,
    #[prop(default="AM".into(),into)] am_label: String,
    #[prop(default="PM".into(),into)] pm_label: String,
    #[prop(optional)] allow_deselect: bool,
    #[prop(optional, into)] min_time: String,
    #[prop(optional, into)] max_time: String,
    #[prop(optional)] disabled_times: Vec<String>,
    #[prop(optional)] disable_time: Option<Callback<String, bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(default = 3)] cols: usize,
    #[prop(default="xs".into(),into)] spacing: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    use c::time_grid as css;
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let styles = styles.resolve("TimeGrid");
    let mut vars = String::new();
    set(
        &mut vars,
        "--time-grid-radius",
        &if radius.is_empty() {
            "var(--mantine-radius-default)".into()
        } else {
            crate::radius(&radius)
        },
    );
    set(&mut vars, "--time-grid-fz", &font_size(&size));
    let control = control_class(&styles, "control", &join(&["mantine-active", css::CONTROL]));
    let style = styles.css("control", "");
    let controls = move || {
        data.get().into_iter().map(|time|{
        let locked=is_time_before(&time,&min_time)||is_time_after(&time,&max_time)
            ||disabled_times.iter().any(|v|same_time(v,&time,with_seconds))||disable_time.is_some_and(|f|f.run(time.clone()));
        let stamp=StoredValue::new(time.clone());
        let active=Memo::new(move|_|value.with(|v|stamp.with_value(|s|same_time(v,s,with_seconds))));
        let label=parse_time(&time).map(|t|format_time(t,format=="12h",with_seconds,&am_label,&pm_label));
        view!{<button type="button" class=control.clone() style=style.clone()
            disabled=move||locked||disabled.get() data-disabled=move||flag(locked||disabled.get())
            data-active=move||flag(active.get()) aria-pressed=move||active.get().to_string()
            on:click=move|_|{
                let next=if active.get_untracked()&&allow_deselect{String::new()}else{time.clone()};
                if value.get_untracked()!=next{value.set(next.clone());if let Some(f)=on_change{f.run(next);}}
            }>{label}</button>}
    }).collect_view()
    };
    let grid = Styles::default().class(
        "root",
        styles.classes("simpleGrid", "mantine-TimeGrid-simpleGrid"),
    );
    view! {<div class=styles.classes("root","mantine-TimeGrid-root") data-size=opt(size) style=styles.css("root",&vars)>
        <SimpleGrid cols spacing styles=grid>{controls}</SimpleGrid>
    </div>}
}
