use super::values::*;
use crate::{AccordionChevron, classes as c, theme::*};
use chrono::{Datelike, Duration};
use leptos::prelude::*;

#[derive(Clone, Default)]
pub struct DayOptions {
    pub selected: bool,
    pub disabled: bool,
    pub in_range: bool,
    pub first_in_range: bool,
    pub last_in_range: bool,
    pub class: String,
    pub style: String,
    pub aria_label: String,
    pub on_click: Option<Callback<CalendarDate>>,
}
pub(super) fn named(base: &str, selector: &str, part: &str) -> String {
    let module = base
        .split_whitespace()
        .find(|s| s.starts_with("m_"))
        .unwrap_or_default();
    join(&[module, &format!("mantine-{selector}-{part}")])
}
pub(super) fn control_class(styles: &Styles, name: &str, base: &str) -> String {
    styles.classes(
        name,
        &join(&["mantine-focus-auto", base, c::unstyled_button::ROOT]),
    )
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) struct Markers {
    pub selected: bool,
    pub in_range: bool,
    pub first: bool,
    pub last: bool,
    pub focus: bool,
    pub hovered: bool,
}
#[derive(Default)]
pub(super) struct DayCell {
    pub size: String,
    pub full: bool,
    pub hidden: bool,
    pub outside: bool,
    pub weekend: bool,
    pub highlight_today: bool,
    pub disabled: Signal<bool>,
    pub is_static: bool,
    pub markers: Signal<Markers>,
    pub styles: Styles,
    pub selector: &'static str,
    pub extra_class: String,
    pub extra_style: String,
}
impl DayCell {
    pub fn render(self, day: CalendarDate, content: Option<AnyView>) -> AnyView {
        let Self {
            size,
            full,
            hidden,
            outside,
            weekend,
            highlight_today,
            disabled,
            is_static,
            markers,
            styles,
            selector,
            extra_class,
            extra_style,
        } = self;
        let mut vars = String::new();
        set(&mut vars, "--day-size", &size_var("day-size", &size));
        if hidden {
            set(&mut vars, "display", "none");
        }
        vars.push_str(&extra_style);
        let class = control_class(
            &styles,
            "day",
            &join(&[&named(c::day::DAY, selector, "day"), &extra_class]),
        );
        let content = content.unwrap_or_else(|| day.day().into_any());
        let current = day == today();
        macro_rules! render {
            ($tag:ident,$($attr:tt)*)=>{view!{<$tag class=class style=styles.css("day",&vars) data-size=opt(size)
                data-today=flag(current) data-hidden=flag(hidden) data-highlight-today=flag(highlight_today)
                data-disabled=move||flag(disabled.get()) data-weekend=move||flag(!disabled.get()&&!outside&&weekend)
                data-outside=move||flag(!disabled.get()&&outside) data-static=flag(is_static) data-full-width=flag(full)
                data-in-range=move||flag(!disabled.get()&&markers.get().in_range)
                data-selected=move||flag(!disabled.get()&&markers.get().selected)
                data-first-in-range=move||flag(!disabled.get()&&markers.get().first)
                data-last-in-range=move||flag(!disabled.get()&&markers.get().last)
                data-autofocus=move||flag(markers.get().focus) data-week-hovered=move||flag(markers.get().hovered)
                $($attr)*>{content}</$tag>}.into_any()};
        }
        if is_static {
            render!(div,)
        } else {
            render!(button,type="button" disabled=move||disabled.get())
        }
    }
}
#[component]
pub fn Day(
    date: CalendarDate,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] selected: Signal<bool>,
    #[prop(optional, into)] in_range: Signal<bool>,
    #[prop(optional, into)] first_in_range: Signal<bool>,
    #[prop(optional, into)] last_in_range: Signal<bool>,
    #[prop(optional)] outside: bool,
    #[prop(optional)] weekend: bool,
    #[prop(optional)] hidden: bool,
    #[prop(optional)] is_static: bool,
    #[prop(optional)] highlight_today: bool,
    #[prop(optional)] full_width: bool,
    #[prop(optional)] render_day: Option<Callback<CalendarDate, AnyView>>,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let markers = Signal::derive(move || Markers {
        selected: selected.get(),
        in_range: in_range.get(),
        first: first_in_range.get(),
        last: last_in_range.get(),
        ..Default::default()
    });
    DayCell {
        size,
        full: full_width,
        hidden,
        outside,
        weekend,
        highlight_today,
        disabled,
        is_static,
        markers,
        styles: styles.resolve("Day"),
        selector: "Day",
        ..Default::default()
    }
    .render(
        date,
        children
            .map(|c| c())
            .or_else(|| render_day.map(|f| f.run(date))),
    )
}
pub(super) fn picker_control(
    size: String,
    full_width: bool,
    disabled: Signal<bool>,
    markers: Signal<Markers>,
    styles: Styles,
    selector: &str,
    extra: String,
    content: AnyView,
) -> AnyView {
    let mut vars = String::new();
    set(&mut vars, "--dpc-fz", &font_size(&size));
    set(&mut vars, "--dpc-size", &size_var("dpc-size", &size));
    let base = named(c::picker_control::PICKER_CONTROL, selector, "pickerControl");
    view!{<button class=control_class(&styles,"pickerControl",&join(&[&extra,&base])) style=styles.css("pickerControl",&vars)
        type="button" data-picker-control="true" data-size=opt(size) data-full-width=flag(full_width)
        disabled=move||disabled.get() data-disabled=move||flag(disabled.get())
        data-selected=move||flag(!disabled.get()&&markers.get().selected)
        data-in-range=move||flag(!disabled.get()&&!markers.get().selected&&markers.get().in_range)
        data-first-in-range=move||flag(!disabled.get()&&markers.get().first)
        data-last-in-range=move||flag(!disabled.get()&&markers.get().last)
        data-autofocus=move||flag(markers.get().focus)>{content}</button>}.into_any()
}
#[component]
pub fn PickerControl(
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] selected: Signal<bool>,
    #[prop(optional, into)] in_range: Signal<bool>,
    #[prop(optional, into)] first_in_range: Signal<bool>,
    #[prop(optional, into)] last_in_range: Signal<bool>,
    #[prop(optional)] full_width: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let markers = Signal::derive(move || Markers {
        selected: selected.get(),
        in_range: in_range.get(),
        first: first_in_range.get(),
        last: last_in_range.get(),
        ..Default::default()
    });
    picker_control(
        size,
        full_width,
        disabled,
        markers,
        styles.resolve("PickerControl"),
        "PickerControl",
        String::new(),
        children(),
    )
}
#[component]
pub fn WeekdaysRow(
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] locale: String,
    #[prop(optional)] first_day_of_week: Option<u32>,
    #[prop(default="dd".into(),into)] weekday_format: String,
    #[prop(optional_no_strip)] formatter: Option<Callback<CalendarDate, String>>,
    #[prop(optional)] with_week_numbers: bool,
    #[prop(optional)] as_cells: bool,
    #[prop(default = "WeekdaysRow")] selector: &'static str,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let settings = use_dates_context();
    let first = first_day_of_week.unwrap_or(settings.first_day_of_week);
    let locale = opt(locale).unwrap_or_else(|| settings.locale.clone());
    let styles = styles.resolve(selector);
    let mut vars = String::new();
    set(&mut vars, "--wr-fz", &font_size(&size));
    set(&mut vars, "--wr-spacing", &spacing(&size));
    let start = get_start_of_week(today(), first);
    let class = styles.classes(
        "weekday",
        &named(c::weekdays_row::WEEKDAY, selector, "weekday"),
    );
    let labels = with_week_numbers
        .then(|| "#".to_owned())
        .into_iter()
        .chain((0..7).map(|i| {
            let d = start + Duration::days(i);
            formatter.map_or_else(|| format_date(d, &weekday_format, &locale), |f| f.run(d))
        }))
        .map(|label| {
            if as_cells {
                view! {<td class=class.clone() style=styles.css("weekday","")>{label}</td>}
                    .into_any()
            } else {
                view! {<th class=class.clone() style=styles.css("weekday","")>{label}</th>}
                    .into_any()
            }
        })
        .collect_view();
    view! {<tr class=styles.classes("weekdaysRow",&named("",selector,"weekdaysRow")) style=styles.css("weekdaysRow",&vars) data-size=opt(size)>{labels}</tr>}
}
#[component]
pub fn LevelsGroup(
    #[prop(optional, into)] size: String,
    #[prop(optional)] full_width: bool,
    #[prop(default = "LevelsGroup")] selector: &'static str,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let s = styles.resolve(selector);
    view! {<div data-levels-group="true" class=s.classes("levelsGroup",&named(c::levels_group::LEVELS_GROUP,selector,"levelsGroup")) style=s.css("levelsGroup","")
    data-size=opt(size) data-full-width=flag(full_width)>{children()}</div>}
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderControl {
    Previous,
    Level,
    Next,
}
pub const HEADER_CONTROLS: [HeaderControl; 3] = [
    HeaderControl::Previous,
    HeaderControl::Level,
    HeaderControl::Next,
];
#[derive(Clone)]
pub struct NativeLevelSelect {
    pub date: CalendarDate,
    pub level: CalendarLevel,
    pub min_date: Option<CalendarDate>,
    pub max_date: Option<CalendarDate>,
    pub years_range: Option<[i32; 2]>,
    pub locale: String,
    pub on_change: Callback<CalendarDate>,
    pub disabled: bool,
}
impl NativeLevelSelect {
    fn view(self, level: String, select: String, aria: Option<String>) -> AnyView {
        let current = today().year();
        let [start, end] = self.years_range.unwrap_or([
            self.min_date.map_or(current - 100, |d| d.year()),
            self.max_date.map_or(current + 50, |d| d.year()),
        ]);
        let year = self.date.year();
        let month = self.date.month0();
        let change = move |months| {
            self.on_change.run(clamp_date(
                self.min_date,
                self.max_date,
                shift_month(self.date, months),
            ));
        };
        let choose = move |e| {
            if let Ok(n) = event_target_value(&e).parse::<i32>() {
                change(n - month as i32);
            }
        };
        let years = move |e| {
            if let Ok(n) = event_target_value(&e).parse::<i32>() {
                change(12 * (n - year));
            }
        };
        view!{<div class=level data-static="true" data-native-level-select="true">
            {(self.level==CalendarLevel::Month).then(||view!{
                <select class=select.clone() disabled=self.disabled data-select="month" aria-label=aria.clone() on:change=choose>
                    {(0..12).map(|i|view!{<option value=i selected=i==month>{format_date(date(year,i+1,1),"MMMM",&self.locale)}</option>}).collect_view()}
                </select>
            })}
            <select class=select disabled=self.disabled data-select="year" aria-label=aria on:change=years>
                {(start.min(end)..=end.max(start)).map(|n|view!{<option value=n selected=n==year>{n}</option>}).collect_view()}
            </select>
        </div>}.into_any()
    }
}
#[component]
pub fn CalendarHeader(
    #[prop(optional, into)] label: Signal<String>,
    #[prop(optional, into)] next_label: String,
    #[prop(optional, into)] previous_label: String,
    #[prop(optional, into)] level_control_aria_label: String,
    #[prop(optional_no_strip)] next_icon: Option<ViewFn>,
    #[prop(optional_no_strip)] previous_icon: Option<ViewFn>,
    #[prop(optional)] on_previous: Option<Callback<()>>,
    #[prop(optional)] on_next: Option<Callback<()>>,
    #[prop(optional)] on_level_click: Option<Callback<()>>,
    #[prop(default = true)] has_next_level: bool,
    #[prop(default = true)] with_next: bool,
    #[prop(default = true)] with_previous: bool,
    #[prop(default=HEADER_CONTROLS)] header_controls_order: [HeaderControl; 3],
    #[prop(optional, into)] next_disabled: Signal<bool>,
    #[prop(optional, into)] previous_disabled: Signal<bool>,
    #[prop(optional)] prevent_focus: bool,
    #[prop(optional)] full_width: bool,
    #[prop(optional, into)] size: String,
    #[prop(optional_no_strip)] native: Option<NativeLevelSelect>,
    #[prop(default = "CalendarHeader")] selector: &'static str,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    use c::calendar_header as css;
    let s = styles.resolve(selector);
    let mut vars = String::new();
    set(
        &mut vars,
        "--dch-control-size",
        &size_var("dch-control-size", &size),
    );
    set(&mut vars, "--dch-fz", &font_size(&size));
    let part = |name: &str, base: &str| s.classes(name, &named(base, selector, name));
    let controls=header_controls_order.into_iter().map(|control|{
        if control==HeaderControl::Level{
            let level=part("calendarHeaderLevel",css::CALENDAR_HEADER_LEVEL);
            let aria=opt(level_control_aria_label.clone());
            if let Some(select)=native.clone().filter(|n|n.level!=CalendarLevel::Decade){
                return select.view(level,part("calendarHeaderSelect",css::CALENDAR_HEADER_SELECT),aria);
            }
            let class=join(&["mantine-focus-auto",&level,c::unstyled_button::ROOT]);
            if has_next_level{
                return view!{<button type="button" class=class style=s.css("calendarHeaderLevel","") aria-label=aria
                    data-level-control="true" tabindex=if prevent_focus{-1}else{0}
                    on:mousedown=move|e|if prevent_focus{e.prevent_default();}
                    on:click=move|_|if let Some(f)=on_level_click{f.run(());}>{move||label.get()}</button>}.into_any();
            }
            return view!{<div class=class style=s.css("calendarHeaderLevel","") aria-label=aria data-level-control="true" aria-disabled="true" data-static="true" tabindex="-1">{move||label.get()}</div>}.into_any();
        }
        let (show,direction,disabled,aria,click,icon)=if control==HeaderControl::Previous{
            (with_previous,"previous",previous_disabled,&previous_label,on_previous,&previous_icon)
        }else{(with_next,"next",next_disabled,&next_label,on_next,&next_icon)};
        if !show{return ().into_any();}
        let icon=icon.as_ref().map(ViewFn::run).unwrap_or_else(||view!{
            <AccordionChevron attr:style="width:45%;height:45%;display:block" attr:class=part("calendarHeaderControlIcon",css::CALENDAR_HEADER_CONTROL_ICON) attr:data-direction=direction/>
        }.into_any());
        view!{<button type="button" class=control_class(&s,"calendarHeaderControl",&named(css::CALENDAR_HEADER_CONTROL,selector,"calendarHeaderControl"))
            style=s.css("calendarHeaderControl","") data-direction=direction aria-label=opt(aria.clone())
            disabled=move||disabled.get() data-disabled=move||flag(disabled.get()) tabindex=move||if prevent_focus||disabled.get(){-1}else{0}
            on:mousedown=move|e|if prevent_focus{e.prevent_default();}
            on:click=move|_|if let Some(f)=click{f.run(());}>{icon}</button>}.into_any()
    }).collect_view();
    view! {<div class=part("calendarHeader",css::CALENDAR_HEADER) style=s.css("calendarHeader",&vars) data-full-width=flag(full_width) data-size=opt(size)>{controls}</div>}
}
#[component]
pub fn MiniCalendar(
    #[prop(optional)] date: Option<RwSignal<CalendarDate>>,
    #[prop(optional)] default_date: Option<CalendarDate>,
    #[prop(optional)] value: Option<RwSignal<Option<CalendarDate>>>,
    #[prop(optional)] on_change: Option<Callback<CalendarDate>>,
    #[prop(optional)] on_date_change: Option<Callback<CalendarDate>>,
    #[prop(optional)] on_next: Option<Callback<()>>,
    #[prop(optional)] on_previous: Option<Callback<()>>,
    #[prop(optional)] get_day_props: Option<Callback<CalendarDate, DayOptions>>,
    #[prop(default = 7)] number_of_days: usize,
    #[prop(optional)] min_date: Option<CalendarDate>,
    #[prop(optional)] max_date: Option<CalendarDate>,
    #[prop(default="MMM".into(),into)] month_label_format: String,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(optional, into)] locale: String,
    #[prop(default="Previous days".into(),into)] previous_label: String,
    #[prop(default="Next days".into(),into)] next_label: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    use c::mini_calendar as css;
    let value = value.unwrap_or_else(|| RwSignal::new(None));
    let date = date.unwrap_or_else(|| {
        RwSignal::new(default_date.or(value.get_untracked()).unwrap_or_else(today))
    });
    let locale = opt(locale).unwrap_or_else(|| use_dates_context().locale.clone());
    let s = styles.resolve("MiniCalendar");
    let style = s.css(
        "root",
        &format!("--mini-calendar-font-size:{}", font_size(&size)),
    );
    let page = Duration::days(number_of_days as i64);
    let control = |forward: bool, label: String| {
        let disabled = move || {
            if forward {
                max_date.is_some_and(|max| date.get() + page > max)
            } else {
                min_date.is_some_and(|min| date.get() <= min)
            }
        };
        view! {<button type="button" aria-label=label data-direction=if forward{"next"}else{"previous"}
        class=control_class(&s,"control",css::CONTROL) style=s.css("control","") class:mantine-active=move||!disabled()
        data-disabled=move||flag(disabled()) disabled=disabled data-size=size.clone() on:click=move|_|{
            if let Some(f)=if forward{on_next}else{on_previous}{f.run(());}
            let new=date.get_untracked()+if forward{page}else{-page};date.set(new);
            if let Some(f)=on_date_change{f.run(new);}
        }><AccordionChevron attr:data-chevron="true" attr:style="display:block"/></button>}
    };
    let prev = control(false, previous_label);
    let next = control(true, next_label);
    let class = s.classes("root", css::ROOT);
    let days = s.classes("days", css::DAYS);
    let entries = move || {
        let start = date.get();
        (0..number_of_days).map(|i|{
            let current=start+Duration::days(i as i64);
            let props=get_day_props.map(|f|f.run(current)).unwrap_or_default();
            let disabled=props.disabled||min_date.is_some_and(|min|current<min)||max_date.is_some_and(|max|current>max);
            let label=opt(props.aria_label).unwrap_or_else(||to_date_string(current));
            let day=join(&[css::DAY,if disabled{""}else{"mantine-active"},&props.class]);
            view!{<button type="button" class=control_class(&s,"day",&day) style=s.css("day",&props.style)
                aria-label=label disabled=disabled data-disabled=flag(disabled) data-selected=move||flag(props.selected||value.get()==Some(current))
                on:click=move|_|{if let Some(f)=props.on_click{f.run(current);}value.set(Some(current));if let Some(f)=on_change{f.run(current);}}>
                <span class=s.classes("dayMonth",css::DAY_MONTH)>{format_date(current,&month_label_format,&locale)}</span>
                <span class=s.classes("dayNumber",css::DAY_NUMBER)>{current.day()}</span>
            </button>}
        }).collect_view()
    };
    view! {<div class=class data-size=size style=style>{prev}<div class=days>{entries}</div>{next}</div>}
}
