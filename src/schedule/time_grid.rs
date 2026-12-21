use super::{
    axis::*, controls::*, events::*, header::ScheduleViewLevel, interaction::*, layout::*, model::*,
};
use crate::{
    ScrollAreaAutosize,
    classes::{day_view as d, week_view as w},
    dates::*,
    theme::*,
};
use chrono::{Datelike, Timelike};
use leptos::prelude::*;

impl Model {
    pub fn time_labels(self, week: bool) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let axis = c.axis();
        let slots = axis.slots();
        let class = if week {
            c.class("weekViewSlotLabel", w::WEEK_VIEW_SLOT_LABEL)
        } else {
            c.class("dayViewSlotLabel", d::DAY_VIEW_SLOT_LABEL)
        };
        let all = (!week && o.with_all_day_slots).then(
            || view! {<div class=class.clone() data-all-day="true">{c.label("allDay")}</div>},
        );
        let day = self.date.get_untracked();
        let labels = get_slot_label_groups(&slots).into_iter().map(|group| {
            let height = group.slots_count as f64 * axis.interval_minutes as f64 / 60.;
            let label = group.is_label_start.then(|| {
                format_date_time(day.and_time(group.start_time), &o.slot_label_format, &o.locale)
            });
            let hours = get_business_hours_state(
                group.start_time, group.end_time,
                o.business_hours[day_of_week(day) as usize], o.highlight_business_hours,
            );
            let [inside, outside, partial] = get_business_hours_mod(hours);
            view! {<div class=class.clone() style=format!("--slot-label-size:{height};{}", hours.css())
                data-hour-start=flag(week && group.is_hour_start) data-sub-hour=flag(!group.is_hour_start)
                data-business-hours=flag(inside) data-non-business-hours=flag(outside) data-partial-business-hours=flag(partial)>
                {label}
            </div>}
        }).collect_view();
        let root = if week {
            c.class("weekViewSlotLabels", w::WEEK_VIEW_SLOT_LABELS)
        } else {
            c.class("dayViewSlotLabels", d::DAY_VIEW_SLOT_LABELS)
        };
        view! {<div class=root>{all}{labels}</div>}.into_any()
    }
    pub fn slot_button(
        self,
        slot: ScheduleSlot,
        kind: &'static str,
        class: &str,
        label: String,
        columns: usize,
        index: usize,
    ) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let props = o
            .callbacks
            .get_time_slot_props
            .map_or_else(Default::default, |f| f.run(slot.clone()));
        let locked = c.locked() || props.disabled;
        let cb = if !slot.all_day {
            o.callbacks.on_time_slot_click
        } else if c.resources {
            o.callbacks.on_resource_day_click
        } else {
            o.callbacks.on_all_day_slot_click
        };
        let day = slot.start.date();
        let start = slot.start.time();
        let all_day = slot.all_day;
        let hours = get_business_hours_state(
            start,
            slot.end.time(),
            o.business_hours[day_of_week(day) as usize],
            o.highlight_business_hours && !all_day,
        );
        let [inside, outside, partial] = get_business_hours_mod(hours);
        let mut style = hours.css();
        if !all_day && !c.resources {
            let size = f64::from(c.axis().interval_minutes) / 60.;
            set(&mut style, "--slot-size", &size.to_string());
        }
        style.push_str(&props.style);
        let class = join(&[&button(class), &props.class]);
        let label = opt(props.aria_label).unwrap_or(label);
        let copy = slot.clone();
        let click = move |e: web_sys::MouseEvent| {
            if locked || self.suppress_click.get_value() {
                return;
            }
            if let Some(f) = cb {
                f.run((copy.clone(), e));
            }
        };
        let btn = view! {<button type="button" class=class style=style disabled=props.disabled
        aria-label=label tabindex=if locked||index!=0{-1}else{0} data-static=flag(c.locked())
        data-first=flag(kind=="day-time"&&index==0) data-hour-start=flag(!all_day&&start.minute()==0&&start.second()==0)
        data-business-hours=flag(inside) data-non-business-hours=flag(outside) data-partial-business-hours=flag(partial)
        data-all-day=flag(kind=="day-all") data-weekend=flag(c.resources&&c.weekend(day))
        data-today=flag(c.resources&&c.highlight_today()&&day==c.now().date())
        on:click=click></button>};
        self.bind_slot(btn.into_any(), slot, kind, columns, locked)
    }
    fn day_slots(self, day: CalendarDate, week: bool, day_index: usize) -> AnyView {
        let c = self.cfg();
        let axis = c.axis();
        let slots = axis.slots();
        let count = slots.len();
        let class = if week {
            c.class("weekViewDaySlot", w::WEEK_VIEW_DAY_SLOT)
        } else {
            c.class("dayViewSlot", d::DAY_VIEW_SLOT)
        };
        let kind = if week { "week-time" } else { "day-time" };
        let prefix = if week {
            format!("{} {day}", c.label("timeSlot"))
        } else {
            c.label("timeSlot")
        };
        slots
            .into_iter()
            .enumerate()
            .map(|(i, interval)| {
                let slot = ScheduleSlot::timed(day, interval);
                let label = format!("{} {} - {}", prefix, interval.start_time, interval.end_time);
                self.slot_button(slot, kind, &class, label, count, i + count * day_index)
            })
            .collect_view()
            .into_any()
    }
    fn day_events(self, day: CalendarDate, week: bool, events: &[ScheduleEventData]) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let axis = c.axis();
        let bg = if week {
            c.class("weekViewBackgroundEvent", w::WEEK_VIEW_BACKGROUND_EVENT)
        } else {
            c.class("dayViewBackgroundEvent", d::DAY_VIEW_BACKGROUND_EVENT)
        };
        let handle = if week {
            c.class(
                "weekViewBackgroundEventResizeHandle",
                w::WEEK_VIEW_BACKGROUND_EVENT_RESIZE_HANDLE,
            )
        } else {
            c.class(
                "dayViewBackgroundEventResizeHandle",
                d::DAY_VIEW_BACKGROUND_EVENT_RESIZE_HANDLE,
            )
        };
        let background = events
            .iter()
            .filter(|e| e.background && e.on_date(day))
            .filter_map(|e| {
                let (top, height) = get_day_position(e, day, axis);
                if height <= 0.
                    || e.start <= day.and_time(ClockTime::MIN)
                        && e.end >= day.and_time(end_of_day())
                {
                    return None;
                }
                let mut style = if week {
                    format!("top:{top}%;height:{height}%;")
                } else {
                    get_time_axis_event_style(top, height, true, o.min_event_size)
                };
                style.push_str("width:100%;");
                Some(self.booking(
                    e,
                    Booking {
                        background_class: bg.clone(),
                        handle_class: handle.clone(),
                        style,
                        resize: true,
                        ..Default::default()
                    },
                ))
            })
            .collect_view();
        let positioned = position_day_events(
            events
                .iter()
                .filter(|e| !e.background && !is_multiday_event(e) && !is_all_day_event(e, day)),
            day,
            axis,
            o.event_overlap_mode,
        );
        let timed = positioned
            .into_iter()
            .map(|e| {
                let p = e.position;
                let mut style = if week {
                    format!(
                        "{}left:{}%;",
                        get_time_axis_event_style(p.top, p.height, true, o.min_event_size),
                        p.offset
                    )
                } else {
                    format!(
                        "top:{}%;height:{}%;inset-inline-start:{}%;",
                        p.top, p.height, p.offset
                    )
                };
                style.push_str(&format!(
                    "width:{}%;position:absolute;--event-z-index:{};--event-z-index-raised:{};",
                    p.width,
                    p.column + 3,
                    p.overlaps + 3
                ));
                self.booking(
                    e.event,
                    Booking {
                        style,
                        resize: true,
                        cascade: o.event_overlap_mode == EventOverlapMode::Cascade,
                        hanging: if week { "none" } else { "" },
                        ..Default::default()
                    },
                )
            })
            .collect_view();
        let (part, base) = if week {
            ("weekViewDragPreview", w::WEEK_VIEW_DRAG_PREVIEW)
        } else {
            ("dayViewDragPreview", d::DAY_VIEW_DRAG_PREVIEW)
        };
        let preview = self.drag_preview(&[day], None, part, c.class(part, base));
        view! {{background}{timed}{preview}}.into_any()
    }
    fn scroll_time(self, area: NodeRef<leptos::html::Div>) {
        let c = self.cfg();
        let axis = c.axis();
        if let Some(start) = c.o.start_scroll_time {
            Effect::new(move |_| {
                if let Some(area) = area.get() {
                    let fraction =
                        get_current_time_position(start, Some(axis)).clamp(0., 100.) / 100.;
                    request_animation_frame(move || {
                        area.set_scroll_top((area.scroll_height() as f64 * fraction) as i32)
                    });
                }
            });
        }
    }
    fn day_all(self, day: CalendarDate, events: &[ScheduleEventData]) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let mut items = events
            .iter()
            .filter(|e| {
                !e.background
                    && e.on_date(day)
                    && (is_multiday_event(e) || is_all_day_event(e, day))
            })
            .cloned()
            .collect::<Vec<_>>();
        sort_events(&mut items);
        let (visible, hidden) = get_visible_events(items.len(), 2);
        let bookings = items
            .iter()
            .take(visible)
            .map(|e| {
                self.booking(
                    e,
                    Booking {
                        nowrap: true,
                        style: "max-height:50%".into(),
                        ..Default::default()
                    },
                )
            })
            .collect_view();
        let more=(hidden>0).then(||view!{<MoreEvents events=items more_events_count=hidden labels=o.labels.clone()
            mode=o.mode on_event_click=o.callbacks.on_event_click render_event_body=o.callbacks.render_event_body dropdown_type=o.more_events_dropdown_type/>});
        let bg = events
            .iter()
            .filter(|e| {
                e.background
                    && e.start <= day.and_time(ClockTime::MIN)
                    && e.end >= day.and_time(end_of_day())
            })
            .map(|e| {
                self.booking(
                    e,
                    Booking {
                        background_class: c
                            .class("dayViewBackgroundEvent", d::DAY_VIEW_BACKGROUND_EVENT),
                        style: "inset:0".into(),
                        ..Default::default()
                    },
                )
            })
            .collect_view();
        let slot = self.slot_button(
            ScheduleSlot::day(day),
            "day-all",
            &c.class("dayViewSlot", d::DAY_VIEW_SLOT),
            format!("{} {}", c.label("timeSlot"), c.label("allDay")),
            1,
            0,
        );
        view!{<div class=c.class("dayViewAllDay",d::DAY_VIEW_ALL_DAY)>
            <div class=c.class("dayViewAllDayEvents",d::DAY_VIEW_ALL_DAY_EVENTS)>{bg}{bookings}{more}</div>
            {slot}
        </div>}.into_any()
    }
    pub fn day_view(self) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let mut vars = format!("--event-raise-delay:{}ms;", o.event_overlap_raise_delay);
        if !o.radius.is_empty() {
            set(&mut vars, "--day-view-radius", &crate::radius(&o.radius));
        }
        set(&mut vars, "--day-view-slot-height", &length(&o.slot_height));
        set(
            &mut vars,
            "--day-view-all-day-slot-height",
            &length(&o.all_day_slot_height),
        );
        let grid=self.dynamic(|m,day,events|{
            let c=m.cfg();let o=&c.o;
            let area=NodeRef::new();m.scroll_time(area);
            let all=o.with_all_day_slots.then(||m.day_all(day,events));
            let indicator=c.indicator_index(&[day],c.now().date()).map(|_|view!{
                <CurrentTimeIndicator selector=c.selector with_time_bubble=o.with_current_time_bubble with_thumb=!o.with_current_time_bubble axis=c.axis() styles=c.styles.clone()
                    current_time_format=o.slot_label_format.clone() locale=o.locale.clone() get_current_time=o.callbacks.get_current_time
                    start_offset="calc(var(--day-view-slot-labels-width) * -1)" end_offset="0rem" time_bubble_start_offset="calc(var(--day-view-slot-labels-width) * -1 + 30px)"/>
            });
            let content=view!{<div class=c.class("dayViewInner",d::DAY_VIEW_INNER) data-slot-grid="day">
                {m.time_labels(false)}
                <div class=c.class("dayViewSlots",d::DAY_VIEW_SLOTS)>
                    {all}
                    <div class=c.class("dayViewTimeSlots",d::DAY_VIEW_TIME_SLOTS)>
                        {m.day_events(day,false,events)}{indicator}{m.day_slots(day,false,0)}
                    </div>
                </div>
            </div>};
            view!{<ScrollAreaAutosize viewport_ref=area scrollbar_size="4" attr:class=c.class("dayViewScrollArea",d::DAY_VIEW_SCROLL_AREA)>{content}</ScrollAreaAutosize>}.into_any()
        });
        view!{<div class=c.class("dayView",d::DAY_VIEW) style=c.css("dayView",&vars)
            data-hide-sub-hour-grid-lines=flag(!o.with_sub_hour_grid_lines) data-static=flag(c.locked())
            data-slot-dragging=move||flag(self.range.with(Option::is_some)) data-event-interaction=move||flag(self.drag.is_dragging()||self.drag.resizing.with(Option::is_some))>
            {self.date_header()}{grid}
        </div>}.into_any()
    }
    fn week_all(self, days: &[CalendarDate], events: &[ScheduleEventData]) -> AnyView {
        let c = self.cfg();
        let cols = days.len().max(1);
        let mut all = events
            .iter()
            .filter(|e| {
                !e.background && (is_multiday_event(e) || is_all_day_event(e, e.start.date()))
            })
            .collect::<Vec<_>>();
        all.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| b.end.cmp(&a.end)));
        let segments = position_month_events(all, days, usize::MAX);
        let extra = segments
            .iter()
            .map(|s| s.row)
            .max()
            .unwrap_or(0)
            .saturating_sub(1);
        let bg = days
            .iter()
            .enumerate()
            .flat_map(|(i, &day)| {
                events
                    .iter()
                    .filter(move |e| {
                        e.background
                            && e.start <= day.and_time(ClockTime::MIN)
                            && e.end >= day.and_time(end_of_day())
                    })
                    .map(move |e| (i, e))
            })
            .map(|(i, e)| {
                let style = format!(
                    "height:100%;width:{}%;left:{}%;",
                    100. / cols as f64,
                    100. * i as f64 / cols as f64
                );
                self.booking(
                    e,
                    Booking {
                        background_class: c
                            .class("weekViewBackgroundEvent", w::WEEK_VIEW_BACKGROUND_EVENT),
                        style,
                        ..Default::default()
                    },
                )
            })
            .collect_view();
        let bookings=segments.into_iter().map(|s|{
            let style=format!("position:absolute;z-index:2;top:calc({}% + 1px);left:calc({}% + 1px);width:calc({}% - 1px);height:calc(50% - 2px);max-height:calc(50% - 2px);",s.row*50,s.offset(cols),s.width(cols));
            self.booking(s.event,Booking{style,nowrap:true,hanging:s.hanging,..Default::default()})
        }).collect_view();
        let slots = days
            .iter()
            .enumerate()
            .map(|(i, &day)| {
                self.slot_button(
                    ScheduleSlot::day(day),
                    "week-all",
                    &c.class("weekViewDaySlot", w::WEEK_VIEW_DAY_SLOT),
                    format!("{} {day}", c.label("allDay")),
                    cols,
                    i,
                )
            })
            .collect_view();
        view!{<div class=c.class("weekViewAllDaySlots",w::WEEK_VIEW_ALL_DAY_SLOTS)>
            <div class=c.class("weekViewAllDaySlotsLabel",w::WEEK_VIEW_ALL_DAY_SLOTS_LABEL)>{c.label("allDay")}</div>
            <div class=c.class("weekViewAllDaySlotsList",w::WEEK_VIEW_ALL_DAY_SLOTS_LIST)>
                <div class=c.class("weekViewAllDaySlotsEvents",w::WEEK_VIEW_ALL_DAY_SLOTS_EVENTS) style=format!("--extra-rows:{extra}")>{bg}{bookings}</div>
                {slots}
            </div>
        </div>}.into_any()
    }
    pub fn week_view(self) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let mut vars = String::new();
        if !o.radius.is_empty() {
            set(&mut vars, "--week-view-radius", &crate::radius(&o.radius));
        }
        set(
            &mut vars,
            "--week-view-slot-height",
            &length(&o.slot_height),
        );
        set(
            &mut vars,
            "--week-view-all-day-slots-height",
            &length(&o.all_day_slot_height),
        );
        let grid=self.dynamic(|m,day,events|{
            let c=m.cfg();let o=&c.o;
            let area=NodeRef::new();m.scroll_time(area);
            let days=c.week(day);let cols=days.len();
            let now=c.now().date();
            let today=|d|c.highlight_today()&&d==now;
            let mut sheet=format!("--event-raise-delay:{}ms;--number-of-days:{cols};",o.event_overlap_raise_delay);
            let current=c.indicator_index(&days,now);
            let number=o.with_week_number.then(||view!{
                <div class=c.class("weekViewWeekLabel",w::WEEK_VIEW_WEEK_LABEL)>{c.label("week")}</div>
                <div class=c.class("weekViewWeekNumber",w::WEEK_VIEW_WEEK_NUMBER)>{get_week_number(day)}</div>
            });
            let locked=c.locked();
            let headings=days.iter().enumerate().map(|(i,&d)|{
                let label=c.fmt(d,if o.weekday_format.is_empty(){"ddd"}else{&o.weekday_format});
                view!{<button type="button" class=button(&c.class("weekViewDayLabel",w::WEEK_VIEW_DAY_LABEL)) data-today=flag(today(d))
                    data-weekend=flag(c.weekend(d)) tabindex=if !locked&&i==0{0}else{-1} data-static=flag(locked)
                    on:keydown=move|e|crate::dom::navigate(&e,"[data-week-heading]","button",false,false,false)
                    on:click=move|_|if !locked{m.change_view(ScheduleViewLevel::Day);m.change_date(d);}>
                    <div class=c.class("weekViewDayWeekday",w::WEEK_VIEW_DAY_WEEKDAY)>{label}</div>
                    <div class=c.class("weekViewDayNumber",w::WEEK_VIEW_DAY_NUMBER)>{d.day()}</div>
                </button>}
            }).collect_view();
            let columns=days.iter().enumerate().map(|(i,&day)|{
                view!{<div class=c.class("weekViewDay",w::WEEK_VIEW_DAY) data-weekend=flag(c.weekend(day)) data-today=flag(today(day))>
                    <div class=c.class("weekViewDaySlots",w::WEEK_VIEW_DAY_SLOTS) data-today=flag(today(day))>
                        {m.day_events(day,true,events)}{m.day_slots(day,true,i)}
                    </div>
                </div>}
            }).collect_view();
            let all=o.with_all_day_slots.then(||m.week_all(&days,events));
            let indicator=current.map(|i|{
                set(&mut sheet,"--indicator-offset-index",&(i+1).to_string());
                view!{<CurrentTimeIndicator selector=c.selector axis=c.axis() with_time_bubble=o.with_current_time_bubble
                    with_thumb={i!=0 || !o.with_current_time_bubble} styles=c.styles.clone()
                    current_time_format=o.slot_label_format.clone() locale=o.locale.clone() get_current_time=o.callbacks.get_current_time
                    start_offset="calc(100% - (100% / var(--number-of-days)) * (var(--number-of-days) - var(--indicator-offset-index) + 1) + ((var(--number-of-days) - var(--indicator-offset-index) + 1) * var(--indicator-labels-offset)))"
                    end_offset="calc((100% / var(--number-of-days)) * (var(--number-of-days) - var(--indicator-offset-index)) - (var(--number-of-days) - var(--indicator-offset-index)) * var(--indicator-labels-offset))"
                    time_bubble_start_offset="calc(var(--week-view-slots-label-width) - var(--time-bubble-width))"/>}
            });
            let content=view!{
                <div class=c.class("weekViewHeader",w::WEEK_VIEW_HEADER) data-week-heading="true">
                    <div class=c.class("weekViewCorner",w::WEEK_VIEW_CORNER)>{number}</div>
                    {headings}
                </div>
                {all}
                <div class=c.class("weekViewInner",w::WEEK_VIEW_INNER)>{m.time_labels(true)}{indicator}{columns}</div>
            };
            view!{<div class=c.class("weekViewRoot",w::WEEK_VIEW_ROOT) style=c.css("weekViewRoot",&sheet)
                data-slot-grid="week" data-with-weekends=flag(o.with_weekend_days) data-hide-sub-hour-grid-lines=flag(!o.with_sub_hour_grid_lines)
                data-event-interaction=move||flag(m.drag.is_dragging()||m.drag.resizing.with(Option::is_some))>
                <ScrollAreaAutosize viewport_ref=area scrollbar_size="4" attr:class=c.class("weekViewScrollArea",w::WEEK_VIEW_SCROLL_AREA)>{content}</ScrollAreaAutosize>
            </div>}.into_any()
        });
        view!{<div class=c.class("weekView",w::WEEK_VIEW) style=c.css("weekView",&vars) data-static=flag(c.locked())>{self.date_header()}{grid}</div>}.into_any()
    }
}
