use super::{axis::*, controls::*};
use crate::{
    AccordionChevron, classes as c,
    dates::*,
    dom,
    floating::{FLOAT_CSS, Floating},
    theme::*,
};
use chrono::{Datelike, Duration};
use leptos::{context::Provider, prelude::*};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScheduleViewLevel {
    Day,
    #[default]
    Week,
    Month,
    Year,
}
impl From<&str> for ScheduleViewLevel {
    fn from(view: &str) -> Self {
        match view {
            "day" => Self::Day,
            "month" => Self::Month,
            "year" => Self::Year,
            _ => Self::Week,
        }
    }
}
impl ScheduleViewLevel {
    pub const ALL: [Self; 4] = [Self::Day, Self::Week, Self::Month, Self::Year];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }
    pub fn shift(self, day: CalendarDate, n: i32) -> CalendarDate {
        match self {
            Self::Day => day + Duration::days(n as i64),
            Self::Week => day + Duration::weeks(n as i64),
            Self::Month => shift_month(day, n),
            Self::Year => shift_month(day, n * 12),
        }
    }
    fn switch_label(self) -> &'static str {
        match self {
            Self::Day => "switchToDayView",
            Self::Week => "switchToWeekView",
            Self::Month => "switchToMonthView",
            Self::Year => "switchToYearView",
        }
    }
}
#[derive(Clone)]
struct HeaderLabels(Arc<ScheduleLabels>);
fn resolved(labels: ScheduleLabels) -> ScheduleLabels {
    let mut result = use_context::<HeaderLabels>()
        .map(|l| (*l.0).clone())
        .unwrap_or_default();
    result.extend(labels);
    result
}

#[component]
pub fn ScheduleHeader(
    #[prop(default = "ScheduleHeader")] selector: &'static str,
    #[prop(optional)] labels: ScheduleLabels,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve(selector);
    view! {<Provider value=HeaderLabels(Arc::new(labels))>
        <div class=styles.classes("header",&class(c::schedule_header::HEADER,selector,"header"))
            style=styles.css("header","")>{children()}</div>
    </Provider>}
}
#[component]
pub fn ScheduleHeaderControl(
    #[prop(optional, into)] active: Signal<bool>,
    #[prop(optional)] square: bool,
    #[prop(default = true)] interactive: bool,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
    #[prop(default = "HeaderControl")] selector: &'static str,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve(selector);
    let mut vars = String::new();
    if !radius.is_empty() {
        set(&mut vars, "--control-radius", &crate::radius(&radius));
    }
    let class = styles.classes(
        "headerControl",
        &button(&class(
            c::header_control::HEADER_CONTROL,
            selector,
            "headerControl",
        )),
    );
    view! {<button type="button" class=class class:mantine-active=interactive style=styles.css("headerControl",&vars)
    data-interactive=flag(interactive) data-square=flag(square) data-active=move||flag(active.get())
    tabindex=(!interactive).then_some(-1) disabled=move||disabled.get()>{children()}</button>}
}

macro_rules! navigation {
    ($name:ident,$key:literal,$angle:literal)=>{
        #[component]
        pub fn $name(
            #[prop(optional)]labels:ScheduleLabels,
            #[prop(optional,into)]radius:String,
            #[prop(optional,into)]disabled:Signal<bool>,
            #[prop(optional)]styles:Styles,
            #[prop(default="HeaderControl")]selector:&'static str,
        )->impl IntoView{
            let dir=use_direction();
            let label=get_label($key,&resolved(labels));
            let body=if $angle==0{label.clone().into_any()}else{
                let angle=$angle;
                view!{<AccordionChevron attr:style=move||format!("transform:rotate({}deg);width:calc(1rem * var(--mantine-scale));height:calc(1rem * var(--mantine-scale));display:block",if dir.get()==Direction::Rtl{-angle}else{angle})/>}.into_any()
            };
            view!{<ScheduleHeaderControl selector styles radius square={$angle!=0} disabled attr:data-type=$key attr:aria-label=label>{body}</ScheduleHeaderControl>}
        }
    }
}
navigation!(ScheduleHeaderPrevious, "previous", 90);
navigation!(ScheduleHeaderNext, "next", -90);
navigation!(ScheduleHeaderToday, "today", 0);

#[component]
pub fn ScheduleHeaderViewSelect(
    #[prop(into)] value: Signal<ScheduleViewLevel>,
    #[prop(default=ScheduleViewLevel::ALL.to_vec())] views: Vec<ScheduleViewLevel>,
    #[prop(optional)] on_change: Option<Callback<ScheduleViewLevel>>,
    #[prop(optional)] labels: ScheduleLabels,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] styles: Styles,
    #[prop(default = "ViewSelect")] selector: &'static str,
) -> impl IntoView {
    let labels = resolved(labels);
    let styles = styles.resolve(selector);
    let items=views.into_iter().map(|key|{
        let active=Signal::derive(move||value.get()==key);
        let name=get_label(key.as_str(),&labels);
        view!{<ScheduleHeaderControl selector styles=styles.clone() radius=radius.clone() active
            attr:data-type=key.as_str() attr:role="tab" attr:aria-label=get_label(key.switch_label(),&labels)
            attr:aria-selected=move||active.get().to_string() attr:tabindex=move||if active.get(){0}else{-1}
            on:click=move|_|if let Some(f)=on_change{f.run(key);}
            on:keydown=move|e|dom::navigate(&e,"[role=tablist]","[role=tab]",false,true,false)>{name}</ScheduleHeaderControl>}
    }).collect_view();
    view! {<div class=styles.classes("viewSelect",&class(c::view_select::VIEW_SELECT,selector,"viewSelect")) style=styles.css("viewSelect","")
    role="tablist" aria-label=get_label("viewSelectLabel",&labels)>{items}</div>}
}

#[component]
pub fn ScheduleHeaderMonthYearSelect(
    #[prop(optional)] date: Option<RwSignal<CalendarDate>>,
    #[prop(optional)] default_date: Option<CalendarDate>,
    #[prop(optional)] on_change: Option<Callback<CalendarDate>>,
    #[prop(optional)] on_year_change: Option<Callback<i32>>,
    #[prop(optional)] on_month_change: Option<Callback<u32>>,
    #[prop(optional)] start_year: Option<i32>,
    #[prop(optional)] end_year: Option<i32>,
    #[prop(default = true)] with_months: bool,
    #[prop(optional, into)] locale: String,
    #[prop(default="MMMM".into(),into)] months_list_format: String,
    #[prop(optional, into)] label_format: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] labels: ScheduleLabels,
    #[prop(optional)] styles: Styles,
    #[prop(default = "MonthYearSelect")] selector: &'static str,
) -> impl IntoView {
    use c::month_year_select as css;
    let styles = styles.resolve(selector);
    let value = date.unwrap_or_else(|| RwSignal::new(default_date.unwrap_or_else(today)));
    let locale = opt(locale).unwrap_or_else(|| use_dates_context().locale.clone());
    let labels = resolved(labels);
    let start = start_year.unwrap_or_else(|| today().year() - 5);
    let end = end_year.unwrap_or_else(|| today().year() + 5);
    let target = id("month-year");
    let opened = RwSignal::new(false);
    let node = NodeRef::new();
    let mut floating = Floating::at(target.clone(), "bottom-start");
    if with_months {
        floating.width = String::new();
    }
    floating.max_height = f64::INFINITY;
    floating.offset = 3.;
    floating.trap_focus = true;
    floating.return_focus = true;
    floating.attach(
        node,
        opened.into(),
        Callback::new(move |_| opened.set(false)),
    );
    let change = move |next: CalendarDate| {
        value.set(next);
        if let Some(f) = on_change {
            f.run(next);
        }
    };
    let header = styles.clone().class(
        "headerControl",
        styles.classes(
            "monthYearSelectTarget",
            &class(
                css::MONTH_YEAR_SELECT_TARGET,
                selector,
                "monthYearSelectTarget",
            ),
        ),
    );
    let pattern = if label_format.is_empty() {
        if with_months {
            "MMMM YYYY".to_string()
        } else {
            "YYYY".to_string()
        }
    } else {
        label_format
    };
    let months = get_months_list(&locale, &months_list_format);
    let label = move || format_date(value.get(), &pattern, &locale);
    let popup = move || {
        let part = |key, base| styles.classes(key, &class(base, selector, key));
        let controls = button(&part(
            "monthYearSelectControl",
            css::MONTH_YEAR_SELECT_CONTROL,
        ));
        let list = |key: &'static str, items: AnyView| {
            view! {<div data-list="true" class=part("monthYearSelectList",css::MONTH_YEAR_SELECT_LIST)>
            {with_months.then(||view!{<div class=part("monthYearSelectLabel",css::MONTH_YEAR_SELECT_LABEL)>{get_label(key,&labels)}</div>})}{items}</div>}
        };
        let nav = move |e| {
            dom::navigate(
                &e,
                "[data-list]",
                "button:not(:disabled)",
                true,
                true,
                false,
            )
        };
        let month_list=with_months.then(||list("month",months.iter().enumerate().map(|(i,text)|{
            let month=i as u32;
            let active=move||value.get().month0()==month;
            view!{<button type="button" data-type="month" class=controls.clone() data-active=move||flag(active()) tabindex=move||if active(){0}else{-1}
                aria-label=format!("{} {text}",get_label("selectMonth",&labels)) on:keydown=nav on:click=move|_|{
                    let current=value.get_untracked();
                    change(shift_month(current,month as i32-current.month0()as i32));
                    if let Some(f)=on_month_change{f.run(month);}
                }>{text.clone()}</button>}
        }).collect_view().into_any()));
        let years=list("year",(start..=end).map(|year|{
            view!{<button type="button" data-type="year" class=controls.clone() data-active=move||flag(value.get().year()==year)
                aria-label=format!("{} {year}",get_label("selectYear",&labels)) tabindex=move||{
                    let y=value.get().year();if y==year||(!(start..=end).contains(&y)&&year==start){0}else{-1}
                } on:keydown=nav on:click=move|_|{
                    let current=value.get_untracked();
                    change(shift_month(current,(year-current.year())*12));
                    if let Some(f)=on_year_change{f.run(year);}
                    if !with_months{opened.set(false);}
                }>{year}</button>}
        }).collect_view().into_any());
        let class = join(&[
            c::popover::DROPDOWN,
            &part("monthYearSelectDropdown", css::MONTH_YEAR_SELECT_DROPDOWN),
        ]);
        let style=styles.css("monthYearSelectDropdown",&format!("{FLOAT_CSS};--popover-shadow:var(--mantine-shadow-md);--popover-radius:var(--schedule-radius,var(--mantine-radius-default));"));
        view! {<div node_ref=node class=class popover="manual" role="dialog" style=style data-with-months=flag(with_months)>{month_list}{years}</div>}
    };
    view! {<ScheduleHeaderControl selector styles=header radius attr:id=target attr:data-with-months=flag(with_months)
        attr:aria-haspopup="dialog" attr:aria-expanded=move||opened.get().to_string() on:click=move|_|opened.update(|v| *v = !*v)>
        {label}
    </ScheduleHeaderControl>{move||opened.get().then(&popup)}}
}
