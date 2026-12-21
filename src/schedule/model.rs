use super::{axis::*, controls::*, events::*, header::*, layout::*};
use crate::{Choice, NativeSelect, classes as c, dates::*, theme::*};
use chrono::{Datelike, Duration};
use leptos::{context::Provider, prelude::*};
use std::sync::Arc;
use web_sys::{DataTransfer, MouseEvent};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleSlot {
    pub start: CalendarDateTime,
    pub end: CalendarDateTime,
    pub resource_id: Option<String>,
    pub all_day: bool,
}
impl ScheduleSlot {
    pub fn day(day: CalendarDate) -> Self {
        let start = day.and_time(ClockTime::MIN);
        Self {
            start,
            end: start + Duration::days(1),
            resource_id: None,
            all_day: true,
        }
    }
    pub fn timed(day: CalendarDate, slot: TimeInterval) -> Self {
        Self {
            start: day.and_time(slot.start_time),
            end: day.and_time(slot.end_time),
            resource_id: None,
            all_day: false,
        }
    }
    pub fn resource(mut self, id: &str) -> Self {
        self.resource_id = Some(id.to_owned());
        self
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScheduleAction {
    Drop,
    Resize(ResizeEdge),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchedulePlacement {
    pub action: ScheduleAction,
    pub event: ScheduleEventData,
    pub candidate: ScheduleEventData,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlacementRejected {
    pub placement: SchedulePlacement,
    pub conflicts: Vec<ScheduleEventData>,
}
#[derive(Clone, Default)]
pub struct ScheduleCallbacks {
    pub on_date_change: Option<Callback<CalendarDate>>,
    pub on_view_change: Option<Callback<ScheduleViewLevel>>,
    pub on_selected_date_change: Option<Callback<CalendarDate>>,
    pub on_event_click: Option<ScheduleEventClick>,
    pub on_day_click: Option<Callback<(CalendarDate, MouseEvent)>>,
    pub on_month_click: Option<Callback<CalendarDate>>,
    pub on_year_click: Option<Callback<CalendarDate>>,
    pub on_week_number_click: Option<Callback<CalendarDate>>,
    pub on_time_slot_click: Option<Callback<(ScheduleSlot, MouseEvent)>>,
    pub on_all_day_slot_click: Option<Callback<(ScheduleSlot, MouseEvent)>>,
    pub on_slot_drag_end: Option<Callback<ScheduleSlot>>,
    pub on_event_drag_start: Option<Callback<ScheduleEventData>>,
    pub on_event_drag_end: Option<Callback<()>>,
    pub on_event_drop: Option<Callback<SchedulePlacement>>,
    pub on_event_resize: Option<Callback<SchedulePlacement>>,
    pub on_external_event_drop: Option<Callback<(DataTransfer, ScheduleSlot)>>,
    pub on_external_drop_rejected: Option<Callback<(DataTransfer, ScheduleSlot)>>,
    pub on_event_placement_rejected: Option<Callback<PlacementRejected>>,
    pub can_drag_event: Option<Callback<ScheduleEventData, bool>>,
    pub can_resize_event: Option<Callback<ScheduleEventData, bool>>,
    pub can_resize_event_to: Option<Callback<SchedulePlacement, bool>>,
    pub can_drop_event: Option<Callback<SchedulePlacement, bool>>,
    pub can_drop_external_event: Option<Callback<(DataTransfer, ScheduleSlot), bool>>,
    pub conflicts: Option<Callback<(ScheduleEventData, ScheduleEventData), bool>>,
    pub render_event_body: Option<RenderEventBody>,
    pub render_resource_label: Option<Callback<ScheduleResourceData, AnyView>>,
    pub render_group_label: Option<Callback<ScheduleResourceGroup, AnyView>>,
    pub on_resource_day_click: Option<Callback<(ScheduleSlot, MouseEvent)>>,
    pub get_current_time: Option<Callback<(), CalendarDateTime>>,
    pub get_day_props: Option<Callback<CalendarDate, DayOptions>>,
    pub get_time_slot_props: Option<Callback<ScheduleSlot, ScheduleSlotOptions>>,
}
#[derive(Clone, Default)]
pub struct ScheduleSlotOptions {
    pub disabled: bool,
    pub class: String,
    pub style: String,
    pub aria_label: String,
}
#[derive(Clone)]
pub struct ScheduleOptions {
    pub locale: String,
    pub first_day_of_week: Option<u32>,
    pub weekend_days: Option<Vec<u32>>,
    pub with_weekend_days: bool,
    pub with_week_days: bool,
    pub with_week_numbers: bool,
    pub with_week_number: bool,
    pub with_outside_days: Option<bool>,
    pub consistent_weeks: bool,
    pub highlight_today: Option<bool>,
    pub radius: String,
    pub labels: ScheduleLabels,
    pub with_header: bool,
    pub with_agenda: bool,
    pub with_all_day_slots: bool,
    pub with_sub_hour_grid_lines: bool,
    pub with_current_time_indicator: Option<bool>,
    pub force_current_time_indicator: bool,
    pub with_current_time_bubble: bool,
    pub slot_label_format: String,
    pub weekday_format: String,
    pub week_label_format: String,
    pub event_time_format: String,
    pub date_header_format: String,
    pub header_format: String,
    pub month_label_format: String,
    pub start_time: ClockTime,
    pub end_time: ClockTime,
    pub slot_label_interval: u32,
    pub interval_minutes: Option<u32>,
    pub slot_height: String,
    pub all_day_slot_height: String,
    pub time_label_width: String,
    pub resource_label_width: String,
    pub slot_width: String,
    pub row_height: String,
    pub day_width: String,
    pub group_label_width: String,
    pub start_scroll_date: Option<CalendarDate>,
    pub min_event_size: f64,
    pub max_events_per_day: usize,
    pub max_events_per_time_slot: usize,
    pub business_hours: [Option<[ClockTime; 2]>; 7],
    pub highlight_business_hours: bool,
    pub start_scroll_time: Option<ClockTime>,
    pub event_overlap_mode: EventOverlapMode,
    pub event_overlap_raise_delay: u32,
    pub with_events_drag_and_drop: bool,
    pub with_drag_slot_select: bool,
    pub with_event_resize: bool,
    pub event_drag_interval: Option<u32>,
    pub event_resize_interval: Option<u32>,
    pub prevent_event_overlap: bool,
    pub with_interactive_background_events: bool,
    pub recurrence_expansion_limit: u16,
    pub mode: &'static str,
    pub layout: &'static str,
    pub views: Vec<ScheduleViewLevel>,
    pub more_events_dropdown_type: &'static str,
    pub groups: Vec<ScheduleResourceGroup>,
    pub callbacks: ScheduleCallbacks,
}
impl Default for ScheduleOptions {
    fn default() -> Self {
        Self {
            locale: String::new(),
            first_day_of_week: None,
            weekend_days: None,
            with_weekend_days: true,
            with_week_days: true,
            with_week_numbers: false,
            with_week_number: true,
            with_outside_days: None,
            consistent_weeks: true,
            highlight_today: None,
            radius: String::new(),
            labels: ScheduleLabels::new(),
            with_header: true,
            with_agenda: false,
            with_all_day_slots: true,
            with_sub_hour_grid_lines: true,
            with_current_time_indicator: None,
            force_current_time_indicator: false,
            with_current_time_bubble: true,
            slot_label_format: "HH:mm".into(),
            weekday_format: String::new(),
            week_label_format: "MMM DD".into(),
            event_time_format: "HH:mm".into(),
            date_header_format: "dddd, MMMM D".into(),
            header_format: "MMMM D, YYYY".into(),
            month_label_format: "MMMM".into(),
            start_time: ClockTime::MIN,
            end_time: end_of_day(),
            slot_label_interval: 60,
            interval_minutes: None,
            slot_height: String::new(),
            all_day_slot_height: String::new(),
            time_label_width: String::new(),
            resource_label_width: String::new(),
            slot_width: String::new(),
            row_height: String::new(),
            day_width: String::new(),
            group_label_width: String::new(),
            start_scroll_date: None,
            min_event_size: 1.,
            max_events_per_day: 2,
            max_events_per_time_slot: 2,
            business_hours: [Some([parse_time("09:00").unwrap(), parse_time("17:00").unwrap()]); 7],
            highlight_business_hours: false,
            start_scroll_time: None,
            event_overlap_mode: Default::default(),
            event_overlap_raise_delay: 600,
            with_events_drag_and_drop: false,
            with_drag_slot_select: false,
            with_event_resize: false,
            event_drag_interval: None,
            event_resize_interval: None,
            prevent_event_overlap: false,
            with_interactive_background_events: false,
            recurrence_expansion_limit: DEFAULT_EXPANSION_LIMIT,
            mode: "default",
            layout: "default",
            views: Vec::new(),
            more_events_dropdown_type: "popover",
            groups: Vec::new(),
            callbacks: Default::default(),
        }
    }
}
pub(super) struct Config {
    pub o: ScheduleOptions,
    pub styles: Styles,
    pub selector: &'static str,
    pub first: u32,
    pub weekend: Vec<u32>,
    pub resources: bool,
    pub composite: bool,
    pub view: ScheduleViewLevel,
}
impl Config {
    pub fn label(&self, name: &str) -> String {
        get_label(name, &self.o.labels)
    }
    pub fn class(&self, part: &str, base: &str) -> String {
        self.styles.classes(part, &class(base, self.selector, part))
    }
    pub fn css(&self, part: &str, vars: &str) -> String {
        self.styles.css(part, vars)
    }
    pub fn locked(&self) -> bool {
        self.o.mode == "static"
    }
    pub fn weekend(&self, day: CalendarDate) -> bool {
        self.weekend.contains(&day_of_week(day))
    }
    pub fn week(&self, day: CalendarDate) -> Vec<CalendarDate> {
        get_week_days(day, self.first, &self.weekend, self.o.with_weekend_days)
    }
    pub fn fmt(&self, d: CalendarDate, f: &str) -> String {
        format_date(d, f, &self.o.locale)
    }
    pub fn axis(&self) -> ScheduleTimeAxis {
        let day = self.view == ScheduleViewLevel::Day && !self.resources;
        ScheduleTimeAxis {
            start: self.o.start_time,
            end: self.o.end_time,
            interval_minutes: clamp_interval_minutes(self.o.interval_minutes.unwrap_or(if day {
                15
            } else {
                60
            })),
            label_interval: self.o.slot_label_interval,
        }
    }
    pub fn highlight_today(&self) -> bool {
        self.o
            .highlight_today
            .unwrap_or(self.resources || self.view != ScheduleViewLevel::Week)
    }
    pub fn indicator_index(&self, days: &[CalendarDate], today: CalendarDate) -> Option<usize> {
        if self.o.with_current_time_indicator == Some(false) {
            return None;
        }
        let force = self.o.force_current_time_indicator;
        days.iter().position(|&day| {
            day == today
                || match self.view {
                    ScheduleViewLevel::Day => {
                        force || self.o.with_current_time_indicator == Some(true)
                    }
                    ScheduleViewLevel::Week => {
                        force && !self.resources && day_of_week(day) == day_of_week(today)
                    }
                    _ => false,
                }
        })
    }
    pub fn now(&self) -> CalendarDateTime {
        self.o
            .callbacks
            .get_current_time
            .map_or_else(local_now, |f| f.run(()))
    }
    pub fn visible_range(&self, day: CalendarDate) -> [CalendarDate; 2] {
        match self.view {
            ScheduleViewLevel::Day => [day, day],
            ScheduleViewLevel::Week => [
                get_start_of_week(day, self.first),
                get_end_of_week(day, self.first),
            ],
            ScheduleViewLevel::Month => get_month_range(
                day,
                self.first,
                self.o.with_outside_days.unwrap_or(!self.resources),
                self.o.consistent_weeks,
            ),
            ScheduleViewLevel::Year => [year_start(day), DateUnit::Year.end(day, self.first)],
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Model {
    pub config: StoredValue<Arc<Config>>,
    pub date: RwSignal<CalendarDate>,
    pub selected: RwSignal<CalendarDate>,
    pub view: RwSignal<ScheduleViewLevel>,
    pub agenda: RwSignal<bool>,
    pub drag: DragContext,
    pub range: RwSignal<Option<(ScheduleSlot, ScheduleSlot)>>,
    pub target: RwSignal<Option<super::interaction::DropTarget>>,
    pub resize_preview: RwSignal<Option<super::interaction::ResizePreview>>,
    pub resize_listeners: StoredValue<Vec<gloo_events::EventListener>, LocalStorage>,
    pub events: Signal<Vec<ScheduleEventData>>,
    pub resources: Signal<Vec<ScheduleResourceData>>,
    pub suppress_click: StoredValue<bool>,
}
impl Model {
    pub fn cfg(self) -> Arc<Config> {
        self.config.get_value()
    }
    pub fn change_date(self, day: CalendarDate) {
        if day != self.date.get_untracked() {
            self.date.set(day);
        }
        if let Some(f) = self.cfg().o.callbacks.on_date_change {
            f.run(day);
        }
    }
    pub fn change_view(self, next: ScheduleViewLevel) {
        let c = self.cfg();
        let o = &c.o;
        if c.resources && next == ScheduleViewLevel::Year {
            return;
        }
        if c.composite {
            self.view.set(next);
            self.agenda.set(false);
        }
        if let Some(f) = o.callbacks.on_view_change {
            f.run(next);
        }
    }
    pub fn expand(self, range: [CalendarDate; 2]) -> Vec<ScheduleEventData> {
        let limit = self.cfg().o.recurrence_expansion_limit;
        self.events.with_untracked(|v| {
            expand_recurring_events(
                v,
                range[0].and_time(ClockTime::MIN),
                range[1].and_time(end_of_day()),
                limit,
            )
        })
    }
    pub fn date_header(self) -> AnyView {
        use ScheduleViewLevel::*;
        use c::schedule_header as css;
        let c = self.cfg();
        let o = &c.o;
        if !o.with_header {
            return ().into_any();
        }
        let value = c.view;
        let labels = o.labels.clone();
        let styles = c.styles.clone();
        let selector = c.selector;
        let radius = o.radius.clone();
        let navigate = move |n| {
            self.change_date(if n == 0 {
                self.cfg().now().date()
            } else {
                value.shift(self.date.get_untracked(), n)
            })
        };
        let center = if matches!(value, Month | Year) {
            view!{<ScheduleHeaderMonthYearSelect selector styles=styles.clone() date=self.date radius=radius.clone()
                locale=o.locale.clone() labels=labels.clone() with_months={value==Month}
                on_change=Callback::new(move|d|self.change_date(d))/>}.into_any()
        } else {
            let text = move || {
                let c = self.cfg();
                let day = self.date.get();
                if value == Day {
                    return c.fmt(day, &c.o.header_format);
                }
                let days = c.week(day);
                let start = days.first().copied().unwrap_or(day);
                let end = days.last().copied().unwrap_or(day);
                format!(
                    "{} – {}, {}",
                    c.fmt(start, &c.o.week_label_format),
                    c.fmt(end, &c.o.week_label_format),
                    start.year()
                )
            };
            let style = styles.clone().style(
                "headerControl",
                format!(
                    "min-width:{}",
                    rem(if c.resources && value == Week {
                        180.
                    } else {
                        140.
                    })
                ),
            );
            view!{<ScheduleHeaderControl selector styles=style radius=radius.clone() interactive=false>{text}</ScheduleHeaderControl>}.into_any()
        };
        let mut views = o.views.clone();
        if views.is_empty() {
            views = ScheduleViewLevel::ALL
                .into_iter()
                .filter(|v| !c.resources || *v != Year)
                .collect();
        }
        let choices = views
            .iter()
            .map(|v| Choice::new(v.as_str(), c.label(v.as_str())))
            .collect::<Vec<_>>();
        let view_value = RwSignal::new(value.as_str().to_owned());
        let agenda = |compact: bool| {
            if o.with_agenda && value != Year && !c.resources {
                let label = c.label("agenda");
                let title = label.clone();
                let style = if compact {
                    styles
                        .clone()
                        .class("headerControl", css::COMPACT_AGENDA_CONTROL)
                } else {
                    styles.clone()
                };
                Some(
                    view! {<ScheduleHeaderControl selector radius=radius.clone() active=self.agenda styles=style
                    attr:data-type="agenda" attr:aria-label=title on:click=move|_|self.agenda.update(|v| *v = !*v)>{label.clone()}</ScheduleHeaderControl>},
                )
            } else {
                None
            }
        };
        let agenda_regular = agenda(false);
        let agenda_compact = agenda(true);
        let select_label = c.label("viewSelectLabel");
        let previous = view! {<ScheduleHeaderPrevious selector radius=radius.clone() labels=labels.clone() styles=styles.clone() on:click=move|_|navigate(-1)/>};
        let next = view! {<ScheduleHeaderNext selector radius=radius.clone() labels=labels.clone() styles=styles.clone() on:click=move|_|navigate(1)/>};
        let today = view! {<ScheduleHeaderToday selector radius=radius.clone() labels=labels.clone() styles=styles.clone() on:click=move|_|navigate(0)/>};
        let select = view! {<ScheduleHeaderViewSelect value=value views selector labels=labels.clone() styles=styles.clone() radius
        on_change=Callback::new(move|v|self.change_view(v))/>};
        view!{<ScheduleHeader selector styles labels>
            <div class=css::NAVIGATION_GROUP>{previous}{center}{next}</div>
            <div class=css::TODAY_CONTROL>{today}{agenda_regular}</div>
            <div class=css::COMPACT_CONTROLS>{agenda_compact}
                <NativeSelect data=choices value=view_value aria_label=select_label styles=Styles::default().class("root",css::COMPACT_VIEW_SELECT)
                    on_change=Callback::new(move|s:String|self.change_view(s.as_str().into()))/>
            </div>
            <div class=css::VIEW_SELECT style="margin-inline-start:auto">{select}</div>
        </ScheduleHeader>}.into_any()
    }
    pub fn dynamic(
        self,
        draw: impl Fn(Self, CalendarDate, &[ScheduleEventData]) -> AnyView
        + Send
        + Sync
        + Copy
        + 'static,
    ) -> AnyView {
        let each = move || {
            let day = self.date.get();
            let agenda = self.agenda.get();
            self.events.track();
            self.resources.track();
            [(day, agenda, crate::theme::id("schedule-panel"))]
        };
        view! {<For each key=|(_,_,key)|key.clone() children=move|(day,agenda,_)|{
            let range=self.cfg().visible_range(day);
            let events=self.expand(range);
            if agenda{self.agenda_view(range,&events)}else{draw(self,day,&events)}
        }/>}
        .into_any()
    }
}

pub(super) struct ScheduleRoot {
    pub options: ScheduleOptions,
    pub styles: Styles,
    pub date: RwSignal<CalendarDate>,
    pub view: RwSignal<ScheduleViewLevel>,
    pub selected: RwSignal<CalendarDate>,
    pub events: Signal<Vec<ScheduleEventData>>,
    pub resources: Signal<Vec<ScheduleResourceData>>,
    pub name: &'static str,
    pub range: Option<[CalendarDate; 2]>,
}
impl ScheduleRoot {
    pub fn render(mut self) -> AnyView {
        let ctx = use_dates_context();
        if self.options.locale.is_empty() {
            self.options.locale = ctx.locale.clone();
        }
        let styles = self.styles.resolve(self.name);
        let resources = self.name.starts_with("Resources");
        let composite = matches!(self.name, "Schedule" | "ResourcesSchedule");
        let responsive = self.name == "Schedule" && self.options.layout == "responsive";
        let first = self
            .options
            .first_day_of_week
            .unwrap_or(ctx.first_day_of_week)
            % 7;
        let weekend = self
            .options
            .weekend_days
            .clone()
            .unwrap_or_else(|| ctx.weekend_days.clone());
        let view = self.view;
        let selected = self.selected;
        let date = self.date;
        let events = self.events;
        let source = self.resources;
        let name = self.name;
        let range = self.range;
        let options = self.options;
        let make = |mobile: bool| {
            let o = options.clone();
            let styles = styles.clone();
            let weekend = weekend.clone();
            view!{<For each=move||[view.get()] key=|v|*v children=move|level|{
                let mobile=(mobile||name=="MobileMonthView")&&level!=ScheduleViewLevel::Year;
                let selector=if composite{
                    match (resources,level){
                        (true,ScheduleViewLevel::Day)=>"ResourcesDayView",
                        (true,ScheduleViewLevel::Week)=>"ResourcesWeekView",
                        (true,_)=>"ResourcesMonthView",
                        (false,_) if mobile=>"MobileMonthView",
                        (_,ScheduleViewLevel::Day)=>"DayView",(_,ScheduleViewLevel::Week)=>"WeekView",
                        (_,ScheduleViewLevel::Month)=>"MonthView",(_,ScheduleViewLevel::Year)=>"YearView",
                    }
                }else{name};
                let level=if mobile{ScheduleViewLevel::Month}else{level};
                let config=Config{o:o.clone(),styles:styles.clone().resolve(selector),selector,first,weekend:weekend.clone(),resources,composite,view:level};
                let model=Model{config:StoredValue::new(Arc::new(config)),date,selected,view,agenda:RwSignal::new(false),
                    events,resources:source,range:RwSignal::new(None),target:RwSignal::new(None),drag:DragContext::default(),
                    resize_preview:RwSignal::new(None),resize_listeners:StoredValue::new_local(Vec::new()),
                    suppress_click:StoredValue::new(false)};
                model.bind_interaction();
                view!{<Provider value=model.drag>{{
                    if let Some(range)=range{model.dynamic(move|m,_,_|m.agenda_view(range,&m.expand(range)))}
                    else if mobile{model.dynamic(|m,d,e|m.mobile_month(d,e))}
                    else if resources{model.resources_view()}
                    else{match level{
                        ScheduleViewLevel::Month=>model.month_view(),ScheduleViewLevel::Year=>model.year_view(),
                        ScheduleViewLevel::Day=>model.day_view(),ScheduleViewLevel::Week=>model.week_view(),
                    }}
                }}</Provider>}
            }/>}.into_any()
        };
        let desktop = make(false);
        if !composite {
            return desktop;
        }
        let root = if resources {
            c::resources_schedule::ROOT
        } else {
            c::schedule::ROOT
        };
        let mut vars = String::new();
        if !options.radius.is_empty() {
            set(
                &mut vars,
                "--schedule-radius",
                &crate::radius(&options.radius),
            );
        }
        let content = if responsive {
            let mobile = make(true);
            view!{<div class=styles.classes("desktopView",c::schedule::DESKTOP_VIEW)>{desktop}</div>
                <div class=styles.classes("mobileView",c::schedule::MOBILE_VIEW)>{mobile}</div>}.into_any()
        } else {
            desktop
        };
        view!{<div class=styles.classes("root",root) style=styles.css("root",&vars) data-layout=responsive.then_some("responsive")>{content}</div>}.into_any()
    }
}
