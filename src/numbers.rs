use crate::{
    NumberFormat,
    classes::{self as c, number_input as ni, rolling_number as rn, stat as st},
    input::Field,
    theme::*,
};
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn RollingNumber(
    #[prop(into)] value: Signal<f64>,
    #[prop(optional)] format: NumberFormat,
    #[prop(default = 600)] animation_duration: u32,
    #[prop(default="ease".into(),into)] timing_function: String,
    #[prop(default = true)] tabular_numbers: bool,
    #[prop(optional)] with_live_region: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let css =
        format!("--rn-duration:{animation_duration}ms;--rn-timing-function:{timing_function}");
    let label = Memo::new(move |_| format.format(value.get()));
    let previous = StoredValue::new((value.get_untracked(), label.get_untracked()));
    let digits = move || {
        let text = label.get();
        let number = value.get_untracked();
        let (old, prev) = previous.get_value();
        previous.set_value((number, text.clone()));
        let up = number >= old;
        let last = prev.chars().rev().collect::<Vec<_>>();
        let width = text.chars().count();
        text.chars().enumerate().map(|(i,ch)|{
            let Some(digit)=ch.to_digit(10)else{
                return view!{<span class=rn::CHAR aria-hidden="true">{ch.to_string()}</span>}.into_any();
            };
            let start=last.get(width-i-1).and_then(|ch|ch.to_digit(10)).unwrap_or(digit) as i32;
            let digit=digit as i32;
            let (start,end)=if up&&start>digit{(start,digit+10)}else if !up&&start<digit{(start+10,digit)}else{(start,digit)};
            let style=format!("top:-{end}em;--rn-roll-from:translateY({}em);--rn-roll-to:translateY(0em)",end-start);
            let cells=(0..12.max(start.max(end)+2)).map(|n|view!{<span>{n%10}</span>}).collect_view();
            view!{<span class=rn::DIGIT aria-hidden="true">
                <span class=rn::DIGIT_COLUMN style=style data-direction=if up{"up"}else{"down"}>{cells}</span>
            </span>}.into_any()
        }).collect_view()
    };
    view! {<div class=styles.classes("root",rn::ROOT) style=styles.css("root",&css) data-tabular-numbers=flag(tabular_numbers)
        role=if with_live_region{"status"}else{"img"} aria-label=move||label.get() aria-live=with_live_region.then_some("polite")>
        <span class=rn::COPY_VALUE aria-hidden="true">{move||label.get()}</span>
        {digits}
    </div>}
}

#[component]
pub fn Stat(
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] value: Option<Signal<f64>>,
    #[prop(optional, into)] diff: Option<Signal<f64>>,
    #[prop(default = "up")] positive_direction: &'static str,
    #[prop(default = true)] with_diff_icon: bool,
    #[prop(optional, into)] icon: Option<ViewFnOnce>,
    #[prop(default="md".into(),into)] size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] prefix: String,
    #[prop(optional, into)] suffix: String,
    #[prop(optional)] format: NumberFormat,
    #[prop(optional)] animate: bool,
    #[prop(default = 600)] animation_duration: u32,
    #[prop(optional, into)] loading: Signal<bool>,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let mut vars = String::new();
    for k in ["gap", "label-fz", "value-fz", "diff-fz", "icon-size"] {
        set(
            &mut vars,
            &format!("--stat-{k}"),
            &size_var(&format!("stat-{k}"), &size),
        );
    }
    let body=children.map(|f|f()).unwrap_or_else(||view!{
        {opt(label).map(|v|view!{<StatLabel>{v}</StatLabel>})}
        {move||if loading.get(){
            Some(view!{<StatValue><crate::Skeleton width="3.5em"><span aria-hidden="true">"0000"</span></crate::Skeleton></StatValue>}.into_any())
        }else{
            value.map(|v|{
                let format=format.clone();
                view!{<StatValue prefix=prefix.clone() suffix=suffix.clone() color=color.clone()>
                    {if animate{view!{<RollingNumber value=v format animation_duration/>}.into_any()}
                    else{view!{<crate::NumberFormatter value=v format/>}.into_any()}}
                </StatValue>}.into_any()
            })
        }}
        {move||diff.filter(|d|!loading.get()&&d.get().is_finite()).map(|v|view!{
            <StatDiff value=v positive_direction with_icon=with_diff_icon/>
        })}
    }.into_any());
    view! {<div class=styles.classes("root",st::ROOT) style=styles.css("root",&vars) data-size=size aria-busy=move||flag(loading.get())>
        {icon.map(|v|view!{<StatIcon>{v.run()}</StatIcon>})}
        <div class=styles.classes("body",st::BODY)>{body}</div>
    </div>}
}

#[component]
pub fn StatIcon(children: Children) -> impl IntoView {
    view! {<div class=st::ICON>{children()}</div>}
}
#[component]
pub fn StatLabel(children: Children) -> impl IntoView {
    view! {<div class=st::LABEL>{children()}</div>}
}
#[component]
pub fn StatValue(
    #[prop(optional, into)] prefix: String,
    #[prop(optional, into)] suffix: String,
    #[prop(optional, into)] color: String,
    children: Children,
) -> impl IntoView {
    view! {<div class=st::VALUE style:color=opt(crate::color(&color))>
        {opt(prefix).map(|v|view!{<span class=st::PREFIX>{v}</span>})}
        {children()}
        {opt(suffix).map(|v|view!{<span class=st::SUFFIX>{v}</span>})}
    </div>}
}
#[component]
pub fn StatDiff(
    #[prop(into)] value: Signal<f64>,
    #[prop(default = "up")] positive_direction: &'static str,
    #[prop(default = true)] with_icon: bool,
    #[prop(optional)] formatter: Option<Callback<f64, String>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let custom = formatter.is_some() || children.is_some();
    let rounded = move || {
        if custom {
            value.get()
        } else {
            (value.get() * 10.).round() / 10. + 0.
        }
    };
    let direction = move || {
        if rounded() > 0. {
            "up"
        } else if rounded() < 0. {
            "down"
        } else {
            "none"
        }
    };
    let sentiment = move || {
        if direction() == "none" || positive_direction == "none" {
            "neutral"
        } else if direction() == positive_direction {
            "positive"
        } else {
            "negative"
        }
    };
    let content = children.map(|f| f()).unwrap_or_else(|| {
        view! {<bdi dir="ltr">{move||formatter.map(|f|f.run(value.get())).unwrap_or_else(||{
            format!("{}{}%",if rounded()>0.{"+"}else{""},rounded())
        })}</bdi>}
        .into_any()
    });
    view! {<div class=st::DIFF data-direction=direction data-sentiment=sentiment>
        {move||(with_icon&&direction()!="none").then(||view!{
            <svg viewBox="0 0 16 16" width="1em" height="1em" aria-hidden="true" class=st::DIFF_ICON>
                <path d=move||if direction()=="up"{"M8 4 L13 11 L3 11 Z"}else{"M3 5 L13 5 L8 12 Z"} fill="currentColor"/>
            </svg>
        })}
        {content}
        <crate::VisuallyHidden>{move||match direction(){"up"=>" increase","down"=>" decrease",_=>" no change"}}</crate::VisuallyHidden>
    </div>}
}

pub fn format_countdown(ms: u64, format: &str) -> String {
    const UNITS: [(char, u64); 5] = [
        ('D', 86_400_000),
        ('H', 3_600_000),
        ('m', 60_000),
        ('s', 1000),
        ('S', 1),
    ];
    let mut tokens = Vec::new();
    let mut escaped = false;
    for ch in format.chars() {
        match ch {
            '[' if !escaped => {
                escaped = true;
                continue;
            }
            ']' if escaped => {
                escaped = false;
                continue;
            }
            _ => {}
        }
        let unit = (!escaped)
            .then(|| UNITS.iter().position(|&(c, _)| c == ch))
            .flatten();
        tokens.push((ch, unit));
    }
    let mut values = [0; 5];
    let present = UNITS.map(|(c, _)| tokens.iter().any(|&(ch, u)| u.is_some() && ch == c));
    let smallest = present
        .iter()
        .rposition(|&p| p)
        .map(|i| UNITS[i].1)
        .unwrap_or(1);
    let mut left = ms.div_ceil(smallest).saturating_mul(smallest);
    for (i, (_, factor)) in UNITS.into_iter().enumerate() {
        if present[i] {
            values[i] = if i == 4 { left % 1000 } else { left / factor };
            left %= factor;
        }
    }
    let mut out = String::new();
    let mut it = tokens.into_iter().peekable();
    while let Some((ch, unit)) = it.next() {
        if let Some(i) = unit {
            let mut width = 1;
            while it.next_if_eq(&(ch, unit)).is_some() {
                width += 1;
            }
            let value = if i == 4 {
                values[i] / 10u64.pow(3u32.saturating_sub(width as u32))
            } else {
                values[i]
            };
            out.push_str(&format!("{value:0width$}"));
        } else {
            out.push(ch);
        }
    }
    out
}

#[component]
pub fn StatCountdown(
    #[prop(into)] deadline: Signal<f64>,
    #[prop(default="HH:mm:ss".into(),into)] format: String,
    #[prop(optional, into)] label: String,
    #[prop(optional)] on_finish: Option<Callback<()>>,
    #[prop(optional)] on_tick: Option<Callback<u64>>,
) -> impl IntoView {
    let remaining = RwSignal::new((deadline.get_untracked() - js_sys::Date::now()).max(0.) as u64);
    let precision = if format.contains('S') { 32 } else { 250 };
    Effect::new(move |_| {
        let end = deadline.get();
        let complete = StoredValue::new(false);
        let tick = move || {
            if complete.get_value() {
                return;
            }
            let ms = (end - js_sys::Date::now()).max(0.) as u64;
            remaining.set(ms);
            if let Some(f) = on_tick {
                f.run(ms);
            }
            if ms == 0 {
                complete.set_value(true);
                if let Some(f) = on_finish {
                    f.run(());
                }
            }
        };
        tick();
        if !complete.get_value()
            && let Ok(interval) = set_interval_with_handle(tick, Duration::from_millis(precision))
        {
            on_cleanup(move || interval.clear());
        }
    });
    let content = Memo::new(move |_| format_countdown(remaining.get(), &format));
    view! {<Stat>
        {opt(label).map(|v|view!{<StatLabel>{v}</StatLabel>})}
        <StatValue attr:aria-live="off">{move||content.get()}</StatValue>
    </Stat>}
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ClampBehavior {
    #[default]
    Blur,
    Strict,
    None,
}

#[component]
pub fn NumberInput(
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(optional, into)] aria_label: String,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional)] value: Option<RwSignal<Option<f64>>>,
    #[prop(optional)] default_value: Option<f64>,
    #[prop(optional)] on_change: Option<Callback<Option<f64>>>,
    #[prop(optional)] min: Option<f64>,
    #[prop(optional)] max: Option<f64>,
    #[prop(default = 1.)] step: f64,
    #[prop(default = 0.)] start_value: f64,
    #[prop(optional)] format: NumberFormat,
    #[prop(optional)] clamp_behavior: ClampBehavior,
    #[prop(optional)] hide_controls: bool,
    #[prop(default = true)] with_keyboard_events: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let min = min.unwrap_or(if format.allow_negative { f64::MIN } else { 0. });
    let max = max.unwrap_or(f64::MAX).max(min);
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let element = NodeRef::<leptos::html::Input>::new();
    let decimals = format.decimal_scale;
    let input_mode = if decimals == Some(0) {
        "numeric"
    } else {
        "decimal"
    };
    let format = StoredValue::new(format);
    let render = move |v: Option<f64>| {
        v.map(|n| format.with_value(|f| f.format(n)))
            .unwrap_or_default()
    };
    let display = RwSignal::new(render(value.get_untracked()));
    let last = StoredValue::new(value.get_untracked());
    Effect::new(move |_| {
        let v = value.get();
        if last.get_value() != v {
            last.set_value(v);
            display.set(render(v));
        }
    });
    let commit = move |v: Option<f64>| {
        if value.get_untracked() != v {
            last.set_value(v);
            value.set(v);
            if let Some(f) = on_change {
                f.run(v);
            }
        }
    };
    let change = move |dir: f64| {
        if readonly.get_untracked() || disabled.get_untracked() {
            return;
        }
        let number = value
            .get_untracked()
            .map_or(start_value, |n| n + dir * step);
        let v = number.clamp(min, max);
        let v = format.with_value(|f| f.parse(&f.format(v))).unwrap_or(v);
        let next = Some(v.clamp(min, max));
        display.set(render(next));
        commit(next);
    };
    let controls=(!hide_controls).then(||{
        let button=|up:bool|{
            let off=move||disabled.get()||readonly.get()||value.get().is_some_and(|n|if up{n>=max}else{n<=min});
            let icon=format!("width:var(--ni-chevron-size);height:var(--ni-chevron-size);transform:rotate({}deg)",if up{180}else{0});
            view!{<button type="button" tabindex="-1" aria-hidden="true"
                class=join(&["mantine-focus-auto",ni::CONTROL,c::unstyled_button::ROOT]) data-direction=if up{"up"}else{"down"} disabled=off
                on:mousedown=move|e|e.prevent_default() on:click=move|_|{change(if up{1.}else{-1.});if let Some(el)=element.get_untracked(){let _=el.focus();}}>
                <crate::AccordionChevron attr:style=icon/>
            </button>}
        };
        view!{<div class=styles.classes("controls",ni::CONTROLS) style:--ni-chevron-size=size_var("ni-chevron-size",&size)>
            {button(true)}{button(false)}
        </div>}.into_any()
    });
    let mut styles = styles.resolve("NumberInput");
    if !hide_controls {
        set(
            styles.styles.entry("wrapper".into()).or_default(),
            "--input-right-section-width",
            &size_var("ni-right-section-width", &size),
        );
    }
    let root = styles.classes("root", ni::ROOT);
    let field = Field {
        name: "NumberInput",
        id: id.unwrap_or_else(|| crate::theme::id("number")),
        size,
        variant,
        radius,
        required,
        styles: styles.class("root", root),
        label,
        description,
        error,
        disabled,
        ..Default::default()
    };
    let input = view! {<input node_ref=element id=field.id.clone() name=opt(name) type="text" role="spinbutton"
        class=field.class("input",c::input::INPUT) data-variant=field.variant.clone() data-error=move||flag(!error.with(String::is_empty))
        aria-label=opt(aria_label) aria-describedby=field.described() aria-invalid=move||flag(!error.with(String::is_empty))
        aria-valuenow=move||value.get() aria-valuemin=(min!=f64::MIN).then_some(min) aria-valuemax=(max!=f64::MAX).then_some(max)
        disabled=move||disabled.get() readonly=move||readonly.get() required=required placeholder=opt(placeholder) inputmode=input_mode
        prop:value=move||display.get()
        on:input=move|ev|{
            let raw=event_target_value(&ev);
            let parsed=format.with_value(|f|f.parse(&raw));
            let partial=format.with_value(|f|raw.is_empty()||raw=="-"&&f.allow_negative||raw==f.decimal_separator.to_string());
            let invalid=parsed.is_none()&&!partial||parsed.is_some_and(|v|clamp_behavior==ClampBehavior::Strict&&!(min..=max).contains(&v))
                ||format.with_value(|f|!f.allow_negative&&raw.starts_with('-')||raw.split_once(f.decimal_separator).is_some_and(|(_,s)|decimals.is_some_and(|n|s.trim_end_matches(&f.suffix).len()>n||n==0)));
            if invalid{
                event_target::<web_sys::HtmlInputElement>(&ev).set_value(&display.get_untracked());
            }else{display.set(raw);commit(parsed);}
        }
        on:keydown=move|e|if with_keyboard_events&&matches!(e.key().as_str(),"ArrowUp"|"ArrowDown"){
            e.prevent_default();
            change(if e.key()=="ArrowUp"{1.}else{-1.});
        }
        on:blur=move|_|{
            let v=value.get_untracked().map(|n|if clamp_behavior==ClampBehavior::Blur{n.clamp(min,max)}else{n});
            display.set(render(v));commit(v);
        }
    />};
    field.wrap(input.into_any(), None, controls, false, false)
}
