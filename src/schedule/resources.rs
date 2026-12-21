use super::{
    axis::*, controls::*, events::*, header::ScheduleViewLevel, interaction::*, layout::*, model::*,
};
use crate::{
    ScrollArea,
    classes::{
        resources_day_view as d, resources_month_view as m, resources_week_day_grid,
        resources_week_view as w,
    },
    dates::*,
    theme::*,
};
use chrono::Datelike;
use leptos::prelude::*;
use std::time::Duration;

impl Config {
    pub(super) fn by_day(&self) -> bool {
        self.view == ScheduleViewLevel::Month
            || self.view == ScheduleViewLevel::Week && self.o.layout == "days"
    }
    fn prefix(&self) -> &'static str {
        match self.view {
            ScheduleViewLevel::Day => "resourcesDayView",
            ScheduleViewLevel::Week => "resourcesWeekView",
            _ => "resourcesMonthView",
        }
    }
    fn key(&self, suffix: &str) -> String {
        format!("{}{suffix}", self.prefix())
    }
    fn rc(&self, suffix: &str) -> String {
        let [day, week, month] = match suffix {
            "" => [
                d::RESOURCES_DAY_VIEW,
                w::RESOURCES_WEEK_VIEW,
                m::RESOURCES_MONTH_VIEW,
            ],
            "Root" => [
                d::RESOURCES_DAY_VIEW_ROOT,
                w::RESOURCES_WEEK_VIEW_ROOT,
                m::RESOURCES_MONTH_VIEW_ROOT,
            ],
            "ScrollArea" => [
                d::RESOURCES_DAY_VIEW_SCROLL_AREA,
                w::RESOURCES_WEEK_VIEW_SCROLL_AREA,
                m::RESOURCES_MONTH_VIEW_SCROLL_AREA,
            ],
            "Inner" => [
                d::RESOURCES_DAY_VIEW_INNER,
                w::RESOURCES_WEEK_VIEW_INNER,
                m::RESOURCES_MONTH_VIEW_INNER,
            ],
            "TimeLabelsRow" => [
                d::RESOURCES_DAY_VIEW_TIME_LABELS_ROW,
                w::RESOURCES_WEEK_VIEW_TIME_LABELS_ROW,
                "",
            ],
            "Corner" => [
                d::RESOURCES_DAY_VIEW_CORNER,
                w::RESOURCES_WEEK_VIEW_CORNER,
                m::RESOURCES_MONTH_VIEW_CORNER,
            ],
            "TimeLabel" => [
                d::RESOURCES_DAY_VIEW_TIME_LABEL,
                w::RESOURCES_WEEK_VIEW_TIME_LABEL,
                "",
            ],
            "Row" => [
                d::RESOURCES_DAY_VIEW_ROW,
                w::RESOURCES_WEEK_VIEW_ROW,
                m::RESOURCES_MONTH_VIEW_ROW,
            ],
            "ResourceLabel" => [
                d::RESOURCES_DAY_VIEW_RESOURCE_LABEL,
                w::RESOURCES_WEEK_VIEW_RESOURCE_LABEL,
                m::RESOURCES_MONTH_VIEW_RESOURCE_LABEL,
            ],
            "GroupColumn" => [
                d::RESOURCES_DAY_VIEW_GROUP_COLUMN,
                w::RESOURCES_WEEK_VIEW_GROUP_COLUMN,
                m::RESOURCES_MONTH_VIEW_GROUP_COLUMN,
            ],
            "GroupColumnEmpty" => [
                d::RESOURCES_DAY_VIEW_GROUP_COLUMN_EMPTY,
                w::RESOURCES_WEEK_VIEW_GROUP_COLUMN_EMPTY,
                m::RESOURCES_MONTH_VIEW_GROUP_COLUMN_EMPTY,
            ],
            "RowSlots" => [
                d::RESOURCES_DAY_VIEW_ROW_SLOTS,
                w::RESOURCES_WEEK_VIEW_ROW_SLOTS,
                m::RESOURCES_MONTH_VIEW_ROW_SLOTS,
            ],
            "RowSlot" => [
                d::RESOURCES_DAY_VIEW_ROW_SLOT,
                w::RESOURCES_WEEK_VIEW_ROW_SLOT,
                "",
            ],
            "CurrentTimeIndicator" => [
                d::RESOURCES_DAY_VIEW_CURRENT_TIME_INDICATOR,
                w::RESOURCES_WEEK_VIEW_CURRENT_TIME_INDICATOR,
                "",
            ],
            "CurrentTimeIndicatorLine" => [
                d::RESOURCES_DAY_VIEW_CURRENT_TIME_INDICATOR_LINE,
                w::RESOURCES_WEEK_VIEW_CURRENT_TIME_INDICATOR_LINE,
                "",
            ],
            "CurrentTimeIndicatorThumb" => [
                d::RESOURCES_DAY_VIEW_CURRENT_TIME_INDICATOR_THUMB,
                w::RESOURCES_WEEK_VIEW_CURRENT_TIME_INDICATOR_THUMB,
                "",
            ],
            "CurrentTimeIndicatorTimeBubble" => [
                d::RESOURCES_DAY_VIEW_CURRENT_TIME_INDICATOR_TIME_BUBBLE,
                w::RESOURCES_WEEK_VIEW_CURRENT_TIME_INDICATOR_TIME_BUBBLE,
                "",
            ],
            "BackgroundEvent" => [
                d::RESOURCES_DAY_VIEW_BACKGROUND_EVENT,
                w::RESOURCES_WEEK_VIEW_BACKGROUND_EVENT,
                "",
            ],
            "AllDayEvent" => [
                d::RESOURCES_DAY_VIEW_ALL_DAY_EVENT,
                w::RESOURCES_WEEK_VIEW_ALL_DAY_EVENT,
                "",
            ],
            "ResizeHandle" => [
                d::RESOURCES_DAY_VIEW_RESIZE_HANDLE,
                w::RESOURCES_WEEK_VIEW_RESIZE_HANDLE,
                m::RESOURCES_MONTH_VIEW_RESIZE_HANDLE,
            ],
            "EventWrapper" => [
                d::RESOURCES_DAY_VIEW_EVENT_WRAPPER,
                w::RESOURCES_WEEK_VIEW_EVENT_WRAPPER,
                m::RESOURCES_MONTH_VIEW_EVENT_WRAPPER,
            ],
            "DragPreview" => [
                d::RESOURCES_DAY_VIEW_DRAG_PREVIEW,
                w::RESOURCES_WEEK_VIEW_DRAG_PREVIEW,
                "",
            ],
            "HeaderRows" => ["", w::RESOURCES_WEEK_VIEW_HEADER_ROWS, ""],
            "HeaderContent" => ["", w::RESOURCES_WEEK_VIEW_HEADER_CONTENT, ""],
            "DayLabelsRow" => [
                "",
                w::RESOURCES_WEEK_VIEW_DAY_LABELS_ROW,
                m::RESOURCES_MONTH_VIEW_DAY_LABELS_ROW,
            ],
            "DayLabel" => [
                "",
                w::RESOURCES_WEEK_VIEW_DAY_LABEL,
                m::RESOURCES_MONTH_VIEW_DAY_LABEL,
            ],
            "DayLabelWeekday" => ["", "", m::RESOURCES_MONTH_VIEW_DAY_LABEL_WEEKDAY],
            "DayLabelNumber" => ["", "", m::RESOURCES_MONTH_VIEW_DAY_LABEL_NUMBER],
            "Cell" => ["", "", m::RESOURCES_MONTH_VIEW_CELL],
            _ => [""; 3],
        };
        let base = match self.view {
            ScheduleViewLevel::Day => day,
            ScheduleViewLevel::Week => week,
            _ => month,
        };
        let part = self.key(suffix);
        if self.view == ScheduleViewLevel::Week && self.by_day() {
            let hashes = |s: &str| {
                s.split_whitespace()
                    .find(|s| s.starts_with("m_"))
                    .unwrap_or_default()
                    .to_owned()
            };
            let extra = if suffix.is_empty() {
                hashes(resources_week_day_grid::RESOURCES_WEEK_VIEW)
            } else {
                String::new()
            };
            self.styles.classes(
                &part,
                &join(&[
                    &hashes(month),
                    &hashes(week),
                    &extra,
                    &format!("mantine-{}-{part}", self.selector),
                ]),
            )
        } else {
            self.class(&part, base)
        }
    }
    pub(super) fn resource_days(&self, day: CalendarDate) -> Vec<CalendarDate> {
        match self.view {
            ScheduleViewLevel::Day => vec![day],
            ScheduleViewLevel::Week => self.week(day),
            _ => {
                let count = DateUnit::Month.end(day, self.first).day();
                (1..=count)
                    .filter_map(|d| day.with_day(d))
                    .filter(|d| self.o.with_weekend_days || !self.weekend(*d))
                    .collect()
            }
        }
    }
    fn label_width(&self) -> String {
        let view = self.view.as_str();
        let mut width = format!("var(--resources-{view}-view-resource-label-width)");
        if !self.o.groups.is_empty() {
            width.push_str(&format!(
                " + var(--resources-{view}-view-group-label-width)"
            ));
        }
        width
    }
    fn resource_vars(&self) -> String {
        let mut vars = String::new();
        let pref = self.view.as_str();
        let o = &self.o;
        let mut add = |key: &str, val: String| {
            set(&mut vars, &format!("--resources-{pref}-view-{key}"), &val)
        };
        for (key, value) in [
            ("row-height", &o.row_height),
            ("slot-width", &o.slot_width),
            ("group-label-width", &o.group_label_width),
            ("resource-label-width", &o.resource_label_width),
        ] {
            add(key, length(value));
        }
        if self.by_day() {
            add(
                "day-width",
                if self.view == ScheduleViewLevel::Week && o.day_width.is_empty() {
                    rem(120.)
                } else {
                    length(&o.day_width)
                },
            );
        }
        if !o.radius.is_empty() {
            add("radius", crate::radius(&o.radius));
        }
        vars
    }
}
impl Model {
    fn resource_heading(self, days: &[CalendarDate], slots: &[TimeInterval]) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let week = c.view == ScheduleViewLevel::Week;
        let format = if !o.weekday_format.is_empty() {
            &o.weekday_format
        } else if week {
            "ddd D"
        } else {
            "ddd"
        };
        let style = (!o.groups.is_empty()).then(|| {
            let width = c.label_width();
            format!("flex-basis:calc({width});min-width:calc({width})")
        });
        let corner = view! {<div class=c.rc("Corner") style=style>{c.label("resources")}</div>};
        let labels=days.iter().map(|&day|{
            let today=c.highlight_today()&&day==c.now().date();
            let label=c.fmt(day,format);
            let width=(!c.by_day()).then(||format!("width:calc(var(--resources-week-view-slot-width) * {})",slots.len()));
            let content=if c.by_day(){
                view!{<span class=c.rc("DayLabelWeekday")>{label}</span>
                    {(!week).then(||view!{<span class=c.rc("DayLabelNumber")>{day.day()}</span>})}
                }.into_any()
            }else{label.into_any()};
            view!{<div class=c.rc("DayLabel") style=width data-today=flag(today) data-weekend=flag(c.weekend(day))>{content}</div>}
        }).collect_view();
        if c.by_day() {
            return view! {<div class=c.rc("DayLabelsRow")>{corner}{labels}</div>}.into_any();
        }
        let times=days.iter().flat_map(|day|slots.iter().map(move|t|(*day,t))).map(|(day,t)|{
            let hours=get_business_hours_state(t.start_time,t.end_time,o.business_hours[day_of_week(day)as usize],o.highlight_business_hours);
            let [inside,outside,partial]=get_business_hours_mod(hours);
            view!{<div class=c.rc("TimeLabel") style=hours.css() data-hour-start=flag(t.is_hour_start)
                data-business-hours=flag(inside) data-non-business-hours=flag(outside) data-partial-business-hours=flag(partial)>
                {format_date_time(day.and_time(t.start_time),&o.slot_label_format,&o.locale)}
            </div>}
        }).collect_view();
        if week {
            view! {<div class=c.rc("HeaderRows")>{corner}<div class=c.rc("HeaderContent")>
                <div class=c.rc("DayLabelsRow")>{labels}</div>
                <div class=c.rc("TimeLabelsRow")>{times}</div>
            </div></div>}
            .into_any()
        } else {
            view! {<div class=c.rc("TimeLabelsRow")>{corner}{times}</div>}.into_any()
        }
    }
    fn resource_more(
        self,
        items: Vec<ScheduleEventData>,
        hidden: usize,
        left: f64,
        width: f64,
    ) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let extra = if c.by_day() {
            "bottom:1px;height:18px"
        } else {
            "bottom:0;height:22px;padding-inline:4px"
        };
        let style = format!(
            "position:absolute;left:calc({left}% + 1px);width:calc({width}% - 2px);z-index:4;{extra}"
        );
        view!{<MoreEvents events=items more_events_count=hidden mode=o.mode labels=o.labels.clone()
            dropdown_type=o.more_events_dropdown_type on_event_click=o.callbacks.on_event_click render_event_body=o.callbacks.render_event_body
            styles=Styles::default().style("moreEventsButton",style)/>
        }.into_any()
    }
    fn resource_booking(
        self,
        item: &ScheduleEventData,
        mut style: String,
        segment: Option<&MonthEventSegment<'_>>,
    ) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let resize = o.with_event_resize
            && !item.background
            && !c.locked()
            && o.callbacks
                .can_resize_event
                .is_none_or(|f| f.run(item.clone()));
        let clip_start = segment.is_some_and(|s| s.clip_start);
        let clip_end = segment.is_some_and(|s| s.clip_end);
        let hanging = segment.map_or("", |s| s.hanging);
        let event = self.booking(
            item,
            Booking {
                style: if c.by_day() {
                    "width:100%;height:100%"
                } else {
                    "width:100%;height:100%;padding:0"
                }
                .to_string(),
                nowrap: true,
                horizontal: true,
                size: if c.by_day() { "sm" } else { "" },
                hanging,
                clip_start,
                clip_end,
                ..Default::default()
            },
        );
        let id = item.id.clone();
        let handles = resize.then(|| {
            let colors = use_theme().variant(&item.color, &item.variant, Some(true));
            set(&mut style, "--event-color", &colors.color);
            let actions = EventActions {
                resize: Some(Callback::new(move |(item, edge, e)| {
                    self.resize(item, edge, e, true)
                })),
                context: Some(self.drag),
                ..Default::default()
            };
            let start = !clip_start && !matches!(hanging, "start" | "both");
            let end = !clip_end && !matches!(hanging, "end" | "both");
            actions.handles(
                StoredValue::new(item.clone()),
                c.rc("ResizeHandle"),
                true,
                [start, end],
            )
        });
        view! {<div class=c.rc("EventWrapper") style=style data-resize-event=id.clone()
            data-resizing=move||flag(self.drag.resizing_edge(&id).is_some())>
            {event}{handles}
        </div>}
        .into_any()
    }
    fn resource_calendar(self, days: &[CalendarDate], items: &[&ScheduleEventData]) -> AnyView {
        let c = self.cfg();
        let limit = c.o.max_events_per_time_slot.max(1);
        let cols = days.len().max(1);
        let mut list = items.to_vec();
        list.sort_by_key(|e| !is_multiday_event(e) && !e.spans_whole_days());
        let counts = days
            .iter()
            .map(|&day| list.iter().filter(|e| e.on_date(day)).count())
            .collect::<Vec<_>>();
        // A resource day grid packs background entries into regular rows, but they stay read-only.
        let segments = pack_calendar_events(list.iter().map(|&e| (e, false)), days, limit);
        let mut bars = Vec::new();
        let mut singles = Vec::new();
        for seg in segments {
            let many = is_multiday_event(seg.event) || seg.event.spans_whole_days();
            let compressed = !c.locked() && counts[seg.first..=seg.last].iter().any(|n| *n > limit);
            let height = 100. / limit as f64;
            let row = seg.row;
            let y = if compressed {
                format!(
                    "top:calc((100% - 18px) * {row} / {limit} + 1px);height:calc((100% - 18px) / {limit} - 2px);"
                )
            } else {
                format!(
                    "top:calc({}% + 1px);height:calc({height}% - 2px);",
                    row as f64 * height
                )
            };
            let style = format!(
                "position:absolute;z-index:3;left:calc({}% + 1px);width:calc({}% - 2px);{y}",
                seg.offset(cols),
                seg.width(cols)
            );
            let event = self.resource_booking(seg.event, style, many.then_some(&seg));
            if many {
                bars.push(event);
            } else {
                singles.push(event);
            }
        }
        let more = days
            .iter()
            .enumerate()
            .filter(|(i, _)| counts[*i] > limit && !c.locked())
            .map(|(i, &day)| {
                let items = list
                    .iter()
                    .copied()
                    .filter(|e| e.on_date(day))
                    .cloned()
                    .collect::<Vec<_>>();
                let width = 100. / cols as f64;
                self.resource_more(items, counts[i] - limit, i as f64 * width, width)
            })
            .collect_view();
        view! {{singles}{bars}{more}}.into_any()
    }
    fn resource_timeline(
        self,
        days: &[CalendarDate],
        items: &[&ScheduleEventData],
    ) -> (AnyView, usize) {
        let c = self.cfg();
        let o = &c.o;
        let axis = c.axis();
        let cols = days.len().max(1);
        let limit = o.max_events_per_time_slot.max(1);
        let mut timed = Vec::new();
        for (i, &day) in days.iter().enumerate() {
            let x = |start: f64| (i as f64 * 100. + start) / cols as f64;
            for item in items
                .iter()
                .copied()
                .filter(|e| e.background && e.on_date(day))
            {
                let (left, width) = get_day_position(item, day, axis);
                if width <= 0. {
                    continue;
                }
                let style = format!(
                    "left:{}%;width:{}%;top:0;height:100%;",
                    x(left),
                    width / cols as f64
                );
                timed.push(self.booking(
                    item,
                    Booking {
                        background_class: c.rc("BackgroundEvent"),
                        handle_class: c.rc("ResizeHandle"),
                        style,
                        horizontal: true,
                        resize: true,
                        ..Default::default()
                    },
                ));
            }
            let positioned = position_day_events(
                items.iter().copied().filter(|e| {
                    !e.background && !is_multiday_event(e) && !is_all_day_event(e, day)
                }),
                day,
                axis,
                EventOverlapMode::Columns,
            );
            for item in &positioned {
                let pos = item.position;
                if pos.column >= limit {
                    continue;
                }
                let mut style = get_time_axis_event_style(
                    x(pos.top),
                    pos.height / cols as f64,
                    false,
                    o.min_event_size,
                );
                style.push_str(&if pos.overlaps>limit{format!("top:calc((100% - 22px) * {} / {limit});height:calc((100% - 22px) / {limit});",pos.column)}
                    else{format!("top:{}%;height:{}%;",pos.offset,pos.width)});
                timed.push(self.resource_booking(item.event, style, None));
            }
            if !c.locked() && positioned.len() > limit {
                let refs = positioned.iter().map(|p| p.event).collect::<Vec<_>>();
                for cluster in get_overlap_clusters(&refs) {
                    let hidden = cluster
                        .iter()
                        .filter(|&&i| positioned[i].position.column >= limit)
                        .count();
                    if hidden == 0 {
                        continue;
                    }
                    let left = cluster
                        .iter()
                        .map(|&i| x(positioned[i].position.top))
                        .fold(100., f64::min);
                    let right = cluster
                        .iter()
                        .map(|&i| {
                            let p = positioned[i].position;
                            x(p.top + p.height)
                        })
                        .fold(0., f64::max);
                    let events = cluster.iter().map(|&i| refs[i].clone()).collect();
                    timed.push(self.resource_more(events, hidden, left, right - left));
                }
            }
        }
        let spans = position_month_events(
            items.iter().copied().filter(|e| {
                !e.background && (is_multiday_event(e) || is_all_day_event(e, e.start.date()))
            }),
            days,
            usize::MAX,
        );
        let count = spans.iter().map(|s| s.row + 1).max().unwrap_or(0);
        let all = spans
            .into_iter()
            .map(|span| {
                let mut style = format!(
                    "top:calc({} * (var(--resources-{}-view-all-day-height) + 2px) + 2px);",
                    span.row,
                    c.view.as_str()
                );
                if cols > 1 {
                    style.push_str(&format!(
                        "left:calc({}% + 1px);width:calc({}% - 2px);",
                        span.offset(cols),
                        span.width(cols)
                    ));
                }
                let week = c.view == ScheduleViewLevel::Week;
                let booking = self.booking(
                    span.event,
                    Booking {
                        style: if week {
                            "width:100%;height:100%;overflow:visible"
                        } else {
                            "width:100%;height:100%"
                        }
                        .into(),
                        sticky_label_offset: week.then(|| c.label_width()),
                        nowrap: true,
                        horizontal: true,
                        ..Default::default()
                    },
                );
                view! {<div class=c.rc("AllDayEvent") style=style>{booking}</div>}
            })
            .collect_view();
        (view! {{timed}{all}}.into_any(), count)
    }
    fn resource_cells(
        self,
        row: &ScheduleResourceData,
        index: usize,
        days: &[CalendarDate],
        slots: &[TimeInterval],
    ) -> AnyView {
        let c = self.cfg();
        if c.by_day() {
            return days
                .iter()
                .enumerate()
                .map(|(i, &day)| {
                    let label = format!("{} {}", row.label, c.fmt(day, "MMMM D, YYYY"));
                    self.slot_button(
                        ScheduleSlot::day(day).resource(&row.id),
                        "resource-cell",
                        &c.rc("Cell"),
                        label,
                        days.len(),
                        index * days.len() + i,
                    )
                })
                .collect_view()
                .into_any();
        }
        let cols = days.len() * slots.len();
        let class = c.rc("RowSlot");
        days.iter()
            .flat_map(|day| slots.iter().map(move |t| (*day, *t)))
            .enumerate()
            .map(|(i, (day, t))| {
                let label = format!(
                    "{} {} {day} {} - {}",
                    c.label("resourceSlot"),
                    row.label,
                    t.start_time,
                    t.end_time
                );
                self.slot_button(
                    ScheduleSlot::timed(day, t).resource(&row.id),
                    "resource-time",
                    &class,
                    label,
                    cols,
                    index * cols + i,
                )
            })
            .collect_view()
            .into_any()
    }
    fn resource_indicator(self, days: &[CalendarDate]) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        if o.with_current_time_indicator == Some(false) || c.by_day() || days.is_empty() {
            return ().into_any();
        }
        let days = days.to_vec();
        let axis = c.axis();
        let clock = RwSignal::new(c.now());
        if let Ok(interval) =
            set_interval_with_handle(move || clock.set(self.cfg().now()), Duration::from_secs(60))
        {
            on_cleanup(move || interval.clear());
        }
        (move||{
            let c=self.cfg();let o=&c.o;
            let now=clock.get();
            if !is_in_time_range(now.time(),axis.start,axis.end){return None;}
            let i=c.indicator_index(&days,now.date())?;
            let left=(100.*i as f64+get_current_time_position(now.time(),Some(axis)))/days.len()as f64;
            let labels=c.label_width();
            let label=format_date_time(now,&o.slot_label_format,&o.locale);
            let width=time_bubble_width(&label);
            let style=format!("--indicator-left-offset:calc({labels} + (100% - ({labels})) * {left} / 100);--_time-bubble-width:{width};");
            let bubble=if o.with_current_time_bubble{
                view!{<div class=c.rc("CurrentTimeIndicatorTimeBubble")>{label}</div>}.into_any()
            }else{view!{<div class=c.rc("CurrentTimeIndicatorThumb")></div>}.into_any()};
            Some(view!{<div class=c.rc("CurrentTimeIndicator") style=style>{bubble}<div class=c.rc("CurrentTimeIndicatorLine")></div></div>})
        }).into_any()
    }
    fn resource_grid(self, day: CalendarDate, events: &[ScheduleEventData]) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let pref = c.view.as_str();
        let resources = self.resources.get_untracked();
        let ordered = get_ordered_resources(&resources, &o.groups);
        let days = c.resource_days(day);
        let slots = if c.by_day() {
            Vec::new()
        } else {
            c.axis().slots()
        };
        let heading = self.resource_heading(&days, &slots);
        let indicator = self.resource_indicator(&days);
        let rows=ordered.into_iter().enumerate().map(|(index,row)|{
            let group=if let Some(group)=row.group{
                let label=(row.index==0).then(||{
                    let label=o.callbacks.render_group_label.map_or_else(||group.label.clone().into_any(),|f|f.run(group.clone()));
                    let transform=(row.count>1).then(||format!("transform:translateY(calc(({} * (var(--resources-{pref}-view-row-height) + 1px)) / 2))",row.count-1));
                    view!{<span style=transform>{label}</span>}
                });
                view!{<div class=c.rc("GroupColumn") data-group-position=row.position()>{label}</div>}.into_any()
            }else if !o.groups.is_empty(){view!{<div class=c.rc("GroupColumnEmpty")></div>}.into_any()}else{().into_any()};
            let resource=row.resource;
            let label=o.callbacks.render_resource_label.map_or_else(||resource.label.clone().into_any(),|f|f.run(resource.clone()));
            let items=events.iter().filter(|e|e.resource_id.as_ref()==Some(&resource.id)).collect::<Vec<_>>();
            let (events,all)=if !c.by_day(){
                self.resource_timeline(&days,&items)
            }else if o.with_event_resize && !c.locked(){
                let id = resource.id.clone();
                let days = days.clone();
                let items = items.into_iter().cloned().collect::<Vec<_>>();
                let preview = Memo::new(move |_| self.resize_preview.with(|p| {
                    p.as_ref().map(|p| &p.placement.candidate)
                        .filter(|e| e.resource_id.as_ref() == Some(&id)).cloned()
                }));
                let draw = move || preview.with(|candidate| {
                    let events = items.iter().map(|e| {
                        candidate.as_ref().filter(|v| v.id == e.id).unwrap_or(e)
                    }).collect::<Vec<_>>();
                    self.resource_calendar(&days, &events)
                });
                (draw.into_any(),0)
            }else{
                (self.resource_calendar(&days,&items),0)
            };
            let style=(all>0).then(||format!("min-height:max(var(--resources-{pref}-view-row-height), calc({all} * (var(--resources-{pref}-view-all-day-height) + 2px) + 4px))"));
            let cells=self.resource_cells(resource,index,&days,&slots);
            let preview=(!c.by_day()).then(||self.drag_preview(&days,Some(&resource.id),&c.key("DragPreview"),c.rc("DragPreview")));
            view!{<div class=c.rc("Row") data-resource=resource.id.clone()>
                {group}<div class=c.rc("ResourceLabel") data-has-groups=flag(!o.groups.is_empty())>{label}</div>
                <div class=c.rc("RowSlots") style=style>{events}{preview}{cells}</div>
            </div>}
        }).collect_view();
        let viewport = NodeRef::<leptos::html::Div>::new();
        if o.start_scroll_date.is_some() || o.start_scroll_time.is_some() {
            let i = days
                .iter()
                .position(|d| Some(*d) == o.start_scroll_date)
                .unwrap_or(0);
            let p = o
                .start_scroll_time
                .filter(|_| !c.by_day())
                .map_or(0., |time| {
                    get_current_time_position(time, Some(c.axis())) / 100.
                });
            let ratio = (i as f64 + p) / days.len().max(1) as f64;
            Effect::new(move |_| {
                if let Some(el) = viewport.get() {
                    request_animation_frame(move || {
                        el.set_scroll_left((el.scroll_width() as f64 * ratio) as i32)
                    });
                }
            });
        }
        let inner = view! {<div class=c.rc("Inner") data-slot-grid="resources">{heading}{rows}{indicator}</div>};
        let styles = Styles::default()
            .class("root", c.rc("ScrollArea"))
            .style("root", c.css(&c.key("ScrollArea"), ""));
        view!{<div class=c.rc("Root") style=c.css(&c.key("Root"),"")>
            <ScrollArea viewport_ref=viewport scrollbar_size="4" scrollbars=if c.by_day(){"x"}else{"xy"} styles>{inner}</ScrollArea>
        </div>}.into_any()
    }
    pub fn resources_view(self) -> AnyView {
        let c = self.cfg();
        let layout =
            (c.view == ScheduleViewLevel::Week).then_some(if c.by_day() { "days" } else { "time" });
        let grid = self.dynamic(Self::resource_grid);
        view!{<div class=c.rc("") style=c.css(c.prefix(),&c.resource_vars()) data-layout=layout data-static=flag(c.locked())
            data-slot-dragging=move||flag(self.range.with(Option::is_some)) data-event-interaction=move||flag(self.drag.is_dragging()||self.drag.resizing.with(Option::is_some))>
            {self.date_header()}{grid}
        </div>}.into_any()
    }
}
