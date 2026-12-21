use super::{axis::*, controls::*, events::*, header::*, layout::*, model::*};
use crate::{dates::*, theme::Styles};
use leptos::prelude::*;
use web_sys::MouseEvent;

macro_rules! schedule_component {
    ($view:ident,$level:ident) => {
        #[component]
        pub fn $view(
            #[prop(optional)] date: Option<RwSignal<CalendarDate>>,
            #[prop(optional)] default_date: Option<CalendarDate>,
            #[prop(optional)] range_start: Option<CalendarDate>,
            #[prop(optional)] range_end: Option<CalendarDate>,
            #[prop(optional)] selected_date: Option<RwSignal<CalendarDate>>,
            #[prop(optional)] default_selected_date: Option<CalendarDate>,
            #[prop(optional)] view: Option<RwSignal<ScheduleViewLevel>>,
            #[prop(optional, into)] default_view: Option<ScheduleViewLevel>,
            #[prop(optional, into)] events: Signal<Vec<ScheduleEventData>>,
            #[prop(optional, into)] resources: Signal<Vec<ScheduleResourceData>>,
            #[prop(optional, into)] start_time: Option<String>,
            #[prop(optional, into)] end_time: Option<String>,
            #[prop(optional)] slot_label_interval: Option<u32>,
            #[prop(optional)] first_day_of_week: Option<u32>,
            #[prop(optional)] weekend_days: Option<Vec<u32>>,
            #[prop(optional)] with_weekend_days: Option<bool>,
            #[prop(optional)] with_week_days: Option<bool>,
            #[prop(optional)] with_week_numbers: Option<bool>,
            #[prop(optional)] with_week_number: Option<bool>,
            #[prop(optional)] with_outside_days: Option<bool>,
            #[prop(optional)] consistent_weeks: Option<bool>,
            #[prop(optional)] highlight_today: Option<bool>,
            #[prop(optional)] with_header: Option<bool>,
            #[prop(optional)] with_agenda: Option<bool>,
            #[prop(optional)] with_all_day_slots: Option<bool>,
            #[prop(optional)] with_sub_hour_grid_lines: Option<bool>,
            #[prop(optional)] with_current_time_indicator: Option<bool>,
            #[prop(optional)] with_current_time_bubble: Option<bool>,
            #[prop(optional, into)] locale: Option<String>,
            #[prop(optional, into)] radius: Option<String>,
            #[prop(optional, into)] weekday_format: Option<String>,
            #[prop(optional, into)] header_format: Option<String>,
            #[prop(optional, into)] slot_label_format: Option<String>,
            #[prop(optional, into)] event_time_format: Option<String>,
            #[prop(optional)] interval_minutes: Option<u32>,
            #[prop(optional, into)] slot_height: Option<String>,
            #[prop(optional)] max_events_per_day: Option<usize>,
            #[prop(optional)] max_events_per_time_slot: Option<usize>,
            #[prop(optional, into)] event_overlap_mode: Option<EventOverlapMode>,
            #[prop(optional)] with_events_drag_and_drop: Option<bool>,
            #[prop(optional)] event_drag_interval: Option<u32>,
            #[prop(optional)] with_drag_slot_select: Option<bool>,
            #[prop(optional)] with_event_resize: Option<bool>,
            #[prop(optional)] event_resize_interval: Option<u32>,
            #[prop(optional)] prevent_event_overlap: Option<bool>,
            #[prop(optional)] with_interactive_background_events: Option<bool>,
            #[prop(optional)] highlight_business_hours: Option<bool>,
            #[prop(optional)] labels: Option<ScheduleLabels>,
            #[prop(optional)] mode: Option<&'static str>,
            #[prop(optional)] layout: Option<&'static str>,
            #[prop(optional)] groups: Option<Vec<ScheduleResourceGroup>>,
            #[prop(optional)] on_date_change: Option<Callback<CalendarDate>>,
            #[prop(optional)] on_selected_date_change: Option<Callback<CalendarDate>>,
            #[prop(optional)] on_view_change: Option<Callback<ScheduleViewLevel>>,
            #[prop(optional)] on_time_slot_click: Option<Callback<(ScheduleSlot, MouseEvent)>>,
            #[prop(optional)] on_day_click: Option<Callback<(CalendarDate, MouseEvent)>>,
            #[prop(optional)] on_event_click: Option<ScheduleEventClick>,
            #[prop(optional)] on_event_drop: Option<Callback<SchedulePlacement>>,
            #[prop(optional)] on_event_resize: Option<Callback<SchedulePlacement>>,
            #[prop(optional)] on_slot_drag_end: Option<Callback<ScheduleSlot>>,
            #[prop(optional)] render_event_body: Option<RenderEventBody>,
            #[prop(optional)] options: ScheduleOptions,
            #[prop(optional)] styles: Styles,
        ) -> impl IntoView {
            let mut o = options;
            if let Some(t) = start_time.and_then(|t| parse_time_string(&t)) {
                o.start_time = t;
            }
            if let Some(t) = end_time.and_then(|t| parse_time_string(&t)) {
                o.end_time = t;
            }
            if let Some(n) = slot_label_interval {
                o.slot_label_interval = n;
            }
            if let Some(v) = first_day_of_week {
                o.first_day_of_week = Some(v);
            }
            if let Some(v) = weekend_days {
                o.weekend_days = Some(v);
            }
            if let Some(v) = with_weekend_days {
                o.with_weekend_days = v;
            }
            if let Some(v) = with_week_days {
                o.with_week_days = v;
            }
            if let Some(v) = with_week_numbers {
                o.with_week_numbers = v;
            }
            if let Some(v) = with_week_number {
                o.with_week_number = v;
            }
            if let Some(v) = with_outside_days {
                o.with_outside_days = Some(v);
            }
            if let Some(v) = consistent_weeks {
                o.consistent_weeks = v;
            }
            o.highlight_today = highlight_today.or(o.highlight_today);
            if let Some(v) = with_header {
                o.with_header = v;
            }
            if let Some(v) = with_agenda {
                o.with_agenda = v;
            }
            if let Some(v) = with_all_day_slots {
                o.with_all_day_slots = v;
            }
            if let Some(v) = with_sub_hour_grid_lines {
                o.with_sub_hour_grid_lines = v;
            }
            o.with_current_time_indicator =
                with_current_time_indicator.or(o.with_current_time_indicator);
            if let Some(v) = with_current_time_bubble {
                o.with_current_time_bubble = v;
            }
            if let Some(v) = locale {
                o.locale = v;
            }
            if let Some(v) = radius {
                o.radius = v;
            }
            if let Some(v) = weekday_format {
                o.weekday_format = v;
            }
            if let Some(v) = header_format {
                o.header_format = v;
            }
            if let Some(v) = slot_label_format {
                o.slot_label_format = v;
            }
            if let Some(v) = event_time_format {
                o.event_time_format = v;
            }
            if let Some(v) = interval_minutes {
                o.interval_minutes = Some(v);
            }
            if let Some(v) = slot_height {
                o.slot_height = v;
            }
            if let Some(v) = max_events_per_day {
                o.max_events_per_day = v;
            }
            if let Some(v) = max_events_per_time_slot {
                o.max_events_per_time_slot = v;
            }
            if let Some(v) = event_overlap_mode {
                o.event_overlap_mode = v;
            }
            o.event_drag_interval = event_drag_interval.or(o.event_drag_interval);
            if let Some(v) = with_events_drag_and_drop {
                o.with_events_drag_and_drop = v;
            }
            if let Some(v) = with_drag_slot_select {
                o.with_drag_slot_select = v;
            }
            o.event_resize_interval = event_resize_interval.or(o.event_resize_interval);
            if let Some(v) = with_event_resize {
                o.with_event_resize = v;
            }
            if let Some(v) = prevent_event_overlap {
                o.prevent_event_overlap = v;
            }
            if let Some(v) = with_interactive_background_events {
                o.with_interactive_background_events = v;
            }
            if let Some(v) = highlight_business_hours {
                o.highlight_business_hours = v;
            }
            if let Some(v) = labels {
                o.labels = v;
            }
            if let Some(v) = mode {
                o.mode = v;
            }
            if let Some(v) = layout {
                o.layout = v;
            }
            if let Some(v) = groups {
                o.groups = v;
            }
            if let Some(v) = on_date_change {
                o.callbacks.on_date_change = Some(v);
            }
            if let Some(v) = on_selected_date_change {
                o.callbacks.on_selected_date_change = Some(v);
            }
            if let Some(v) = on_view_change {
                o.callbacks.on_view_change = Some(v);
            }
            if let Some(v) = on_time_slot_click {
                o.callbacks.on_time_slot_click = Some(v);
            }
            if let Some(v) = on_day_click {
                o.callbacks.on_day_click = Some(v);
            }
            if let Some(v) = on_event_click {
                o.callbacks.on_event_click = Some(v);
            }
            if let Some(v) = on_event_drop {
                o.callbacks.on_event_drop = Some(v);
            }
            if let Some(v) = on_event_resize {
                o.callbacks.on_event_resize = Some(v);
            }
            if let Some(v) = on_slot_drag_end {
                o.callbacks.on_slot_drag_end = Some(v);
            }
            if let Some(v) = render_event_body {
                o.callbacks.render_event_body = Some(v);
            }
            let name = stringify!($view);
            let date = date.unwrap_or_else(|| RwSignal::new(default_date.unwrap_or_else(today)));
            let range = (name == "AgendaView").then(|| {
                [
                    range_start.unwrap_or_else(|| date.get_untracked()),
                    range_end.unwrap_or_else(|| date.get_untracked()),
                ]
            });
            let view = view.unwrap_or_else(|| {
                RwSignal::new(default_view.unwrap_or(ScheduleViewLevel::$level))
            });
            let selected = selected_date
                .unwrap_or_else(|| RwSignal::new(default_selected_date.unwrap_or_else(today)));
            ScheduleRoot {
                date,
                view,
                range,
                events,
                resources,
                selected,
                options: o,
                styles,
                name,
            }
            .render()
        }
    };
}
schedule_component!(AgendaView, Day);
schedule_component!(DayView, Day);
schedule_component!(WeekView, Week);
schedule_component!(MonthView, Month);
schedule_component!(MobileMonthView, Month);
schedule_component!(YearView, Year);
schedule_component!(ResourcesDayView, Day);
schedule_component!(ResourcesWeekView, Week);
schedule_component!(ResourcesMonthView, Month);
schedule_component!(Schedule, Week);
schedule_component!(ResourcesSchedule, Day);
