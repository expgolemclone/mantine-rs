use super::{axis::*, controls::*, events::*, header::*, interaction::*, layout::*, model::*};
use crate::{
    AccordionChevron, ScrollArea, Text,
    classes::{agenda_view as ag, mobile_month_view as mobile, month_view as mo, year_view as yr},
    dates::*,
    theme::*,
};
use chrono::{Datelike, Duration};
use leptos::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Grid {
    Month,
    Year,
    Mobile,
}

impl Model {
    fn text(self, key: &str, base: &str, value: String) -> AnyView {
        let c = self.cfg();
        let styles = Styles::default()
            .class("root", c.class(key, base))
            .style("root", c.css(key, ""));
        view! {<Text styles>{value}</Text>}.into_any()
    }
    fn agenda_items(
        self,
        day: CalendarDate,
        items: &[&ScheduleEventData],
        mobile: bool,
    ) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let locked = c.locked();
        let prefix = if mobile {
            "mobileMonthView"
        } else {
            "agendaView"
        };
        let part = |key: &str, a, b| c.class(&format!("{prefix}{key}"), if mobile { a } else { b });
        if items.is_empty() {
            return self.text(
                &format!("{prefix}NoEvents"),
                if mobile {
                    mobile::MOBILE_MONTH_VIEW_NO_EVENTS
                } else {
                    ag::AGENDA_VIEW_NO_EVENTS
                },
                c.label("noEvents"),
            );
        }
        let mut items = items.to_vec();
        items.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| b.end.cmp(&a.end)));
        let body=items.into_iter().map(|item|{
            let stamp=|dt|format_date_time(dt,&o.event_time_format,&o.locale);
            let time=if is_multiday_event(item)||is_all_day_event(item,day){c.label("allDay")}else{format!("{} – {}",stamp(item.start),stamp(item.end))};
            let color=crate::color(&item.color);
            let title=self.text(&format!("{prefix}EventTitle"),"",item.title.clone());
            let time=self.text(&format!("{prefix}EventTime"),if mobile{mobile::MOBILE_MONTH_VIEW_EVENT_TIME}else{ag::AGENDA_VIEW_EVENT_TIME},time);
            let class=part("Event",mobile::MOBILE_MONTH_VIEW_EVENT,ag::AGENDA_VIEW_EVENT);
            let body=part("EventBody",mobile::MOBILE_MONTH_VIEW_EVENT_BODY,ag::AGENDA_VIEW_EVENT_BODY);
            let badge=part("EventColor",mobile::MOBILE_MONTH_VIEW_EVENT_COLOR,ag::AGENDA_VIEW_EVENT_COLOR);
            let cb=o.callbacks.on_event_click;
            let item=(*item).clone();
            view!{<button type="button" class=button(&class) data-static=flag(locked) tabindex=if locked{-1}else{0}
                data-event-id=item.id.clone() on:click=move|e|if !locked&&let Some(f)=cb{f.run((item.clone(),e));}>
                <div class=body><div class=badge style:background-color=color></div><div>{title}{time}</div></div>
            </button>}
        }).collect_view();
        body.into_any()
    }
    pub fn agenda_view(
        self,
        [start, end]: [CalendarDate; 2],
        events: &[ScheduleEventData],
    ) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let mut dates = BTreeMap::<CalendarDate, Vec<&ScheduleEventData>>::new();
        for event in events.iter().filter(|e| !e.background) {
            let mut day = event.start.date().max(start);
            let last = event.end_day().min(end);
            while day <= last {
                dates.entry(day).or_default().push(event);
                day += Duration::days(1);
            }
        }
        let mut vars = String::new();
        let radius = if o.radius.is_empty() {
            "var(--mantine-radius-default)".into()
        } else {
            crate::radius(&o.radius)
        };
        set(&mut vars, "--agenda-view-radius", &radius);
        let header = format!(
            "{} – {}",
            c.fmt(start, &o.header_format),
            c.fmt(end, &o.header_format)
        );
        let empty = dates.is_empty().then(|| {
            self.text(
                "agendaViewNoEvents",
                ag::AGENDA_VIEW_NO_EVENTS,
                c.label("noEvents"),
            )
        });
        let groups=dates.into_iter().map(|(day,items)|{
            view!{<div class=c.class("agendaViewDateGroup",ag::AGENDA_VIEW_DATE_GROUP)>
                {self.text("agendaViewDateHeader",ag::AGENDA_VIEW_DATE_HEADER,c.fmt(day,&o.date_header_format))}
                {self.agenda_items(day,&items,false)}
            </div>}
        }).collect_view();
        view!{<div class=c.class("agendaView",ag::AGENDA_VIEW) style=c.css("agendaView",&vars) data-static=flag(c.locked())>
            <div class=c.class("agendaViewHeader",ag::AGENDA_VIEW_HEADER)>
                {self.text("agendaViewHeaderLabel",ag::AGENDA_VIEW_HEADER_LABEL,header)}
            </div>
            <div class=c.class("agendaViewBody",ag::AGENDA_VIEW_BODY)>{empty}{groups}</div>
        </div>}.into_any()
    }
    fn month_events(self, days: &[CalendarDate], events: &[ScheduleEventData]) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let cols = days.len().max(1);
        let limit = o.max_events_per_day.clamp(1, 10);
        let height = 100. / limit as f64;
        let bg = c.class("monthViewBackgroundEvent", mo::MONTH_VIEW_BACKGROUND_EVENT);
        let nodes=[true,false].into_iter().flat_map(|background|{
            position_month_events(events.iter().filter(move|v|v.background==background),days,limit)
        }).map(|segment|{
            let left=segment.offset(cols);let width=segment.width(cols);
            let top=height*segment.row as f64;
            let style=if segment.event.background{format!("left:calc({left}% + 2px);width:calc({width}% - 3px);")}
                else{format!("position:absolute;top:calc({top}% + 1px);left:calc({left}% + 1px);width:calc({width}% - 2px);height:calc({height}% - 2px);")};
            self.booking(segment.event,Booking{style,background_class:bg.clone(),nowrap:true,hanging:segment.hanging,
                clip_start:segment.clip_start,clip_end:segment.clip_end,..Default::default()})
        }).collect_view();
        let more=days.iter().enumerate().filter_map(|(i,&day)|{
            let all=events.iter().filter(|event|!event.background&&event.on_date(day)).cloned().collect::<Vec<_>>();
            let count=all.len().saturating_sub(limit);
            if count==0{return None;}
            let width=100./cols as f64;let left=i as f64*width;
            let styles=Styles::default().style("moreEventsButton",format!("position:absolute;top:calc(100% - 2px);left:calc({left}% + 1px);width:calc({width}% - 1px);height:22px;padding-inline:4px;"));
            Some(view!{<MoreEvents events=all more_events_count=count labels=o.labels.clone() mode=o.mode styles
                modal_title=c.fmt(day,&o.header_format) dropdown_type=o.more_events_dropdown_type
                render_event_body=o.callbacks.render_event_body on_event_click=o.callbacks.on_event_click/>})
        }).collect_view();
        view! {<div class=c.class("monthViewEvents",mo::MONTH_VIEW_EVENTS)>{nodes}{more}</div>}
            .into_any()
    }
    fn calendar_grid(
        self,
        month: CalendarDate,
        events: &[ScheduleEventData],
        grid: Grid,
    ) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let locked = c.locked();
        let month_grid = grid == Grid::Month;
        let mobile = grid == Grid::Mobile;
        let outside = o.with_outside_days.unwrap_or(!mobile);
        let prefix = match grid {
            Grid::Month => "monthView",
            Grid::Year => "yearView",
            Grid::Mobile => "mobileMonthView",
        };
        let part = |name: &str, m, y, s| {
            c.class(
                &format!("{prefix}{name}"),
                if month_grid {
                    m
                } else if mobile {
                    s
                } else {
                    y
                },
            )
        };
        let weeks = get_month_days(
            month,
            c.first,
            grid == Grid::Year || o.consistent_weeks && (!month_grid || outside),
        );
        let visible =
            |w: &[CalendarDate]| get_visible_week_days(w, &c.weekend, o.with_weekend_days);
        let start = weeks
            .iter()
            .flat_map(|w| visible(w))
            .find(|d| is_same_month(month, *d) || month_grid && outside);
        let heading=o.with_week_days.then(||{
            let format=if o.weekday_format.is_empty(){if month_grid{"ddd"}else{"dd"}}else{&o.weekday_format};
            let days=visible(&weeks[0]).into_iter().map(|day|{
                let mut label=c.fmt(day,format);
                if grid==Grid::Year&&o.weekday_format.is_empty(){label=label.chars().take(1).collect();}
                view!{<div class=part("Weekday",mo::MONTH_VIEW_WEEKDAY,yr::YEAR_VIEW_WEEKDAY,mobile::MOBILE_MONTH_VIEW_WEEKDAY)>{label}</div>}
            }).collect_view();
            view!{<div class=part("Weekdays",mo::MONTH_VIEW_WEEKDAYS,yr::YEAR_VIEW_WEEKDAYS,mobile::MOBILE_MONTH_VIEW_WEEKDAYS)>
                {o.with_week_numbers.then(||view!{<div class=part("WeekdaysCorner",mo::MONTH_VIEW_WEEKDAYS_CORNER,yr::YEAR_VIEW_WEEKDAYS_CORNER,mobile::MOBILE_MONTH_VIEW_WEEKDAYS_CORNER)></div>})}{days}
            </div>}
        });
        let rows=weeks.into_iter().map(|week|{
            let days=visible(&week);
            let cols=days.len();
            let number=o.with_week_numbers.then(||{
                let label=week_number(&week);
                let class=part("WeekNumber",mo::MONTH_VIEW_WEEK_NUMBER,yr::YEAR_VIEW_WEEK_NUMBER,mobile::MOBILE_MONTH_VIEW_WEEK_NUMBER);
                view!{<button type="button" class=button(&class) aria-label=format!("{} {label}",c.label("week")) tabindex=if locked{-1}else{0}
                    data-static=flag(locked) on:click=move|_|if !locked{
                        let cb=self.cfg().o.callbacks.on_week_number_click;
                        if month_grid{self.change_view(ScheduleViewLevel::Week);self.change_date(week[0]);}
                        if let Some(f)=cb{f.run(week[0]);}
                    }>{label}</button>}
            });
            let events_row=month_grid.then(||self.month_events(&days,events));
            let controls=days.into_iter().map(|day|{
                let other=!is_same_month(day,month);
                let hidden=other&&!outside;
                let class=part("Day",mo::MONTH_VIEW_DAY,yr::YEAR_VIEW_DAY,mobile::MOBILE_MONTH_VIEW_DAY);
                let props=o.callbacks.get_day_props.map_or_else(Default::default,|f|f.run(day));
                if hidden&&!mobile{
                    return view!{<div class=class data-slot="calendar" data-day-placeholder="true" data-static="true" style=props.style></div>}.into_any();
                }
                let in_order=Some(day)==start&&!locked&&!hidden;
                let today=c.highlight_today()&&day==c.now().date();
                let aria=opt(props.aria_label).unwrap_or_else(||c.fmt(day,"MMMM D, YYYY"));
                let locked=locked||props.disabled||hidden;
                let content=if hidden{().into_any()}else if month_grid{
                    view!{<span class=c.class("monthViewDayLabel",mo::MONTH_VIEW_DAY_LABEL)>{day.day()}</span>}.into_any()
                }else{
                    let indicators=events.iter().filter(|e|!e.background&&e.on_date(day)).take(3).map(|e|{
                        view!{<div class=part("DayIndicator","",yr::YEAR_VIEW_DAY_INDICATOR,mobile::MOBILE_MONTH_VIEW_DAY_INDICATOR)
                            style:background-color=crate::color(&e.color)></div>}
                    }).collect_view();
                    view!{{day.day()}<div class=part("DayIndicators","",yr::YEAR_VIEW_DAY_INDICATORS,mobile::MOBILE_MONTH_VIEW_DAY_INDICATORS)>{indicators}</div>}.into_any()
                };
                let cls=join(&[&button(&class),&props.class]);
                let click=move|e|{
                    if locked||self.suppress_click.get_value(){return;}
                    let c=self.cfg();
                    if mobile{
                        self.selected.set(day);
                        if let Some(f)=c.o.callbacks.on_selected_date_change{f.run(day);}
                    }
                    if let Some(f)=props.on_click{f.run(day);}
                    if let Some(f)=c.o.callbacks.on_day_click{f.run((day,e));}
                };
                let btn=view!{<button type="button" class=cls style=props.style tabindex=if in_order{0}else{-1} aria-label=aria
                    data-outside=flag(other) data-hidden=flag(hidden) data-static=flag(c.locked()) disabled=props.disabled
                    data-today=flag(today) data-weekend=flag(c.weekend(day)) data-date=to_date_string(day)
                    data-selected=move||flag(props.selected||mobile&&self.selected.get()==day) on:click=click>{content}</button>};
                self.bind_slot(btn.into_any(),ScheduleSlot::day(day),"calendar",cols,locked)
            }).collect_view();
            view!{<div class=part("Week",mo::MONTH_VIEW_WEEK,yr::YEAR_VIEW_WEEK,mobile::MOBILE_MONTH_VIEW_WEEK)>{number}{events_row}{controls}</div>}
        }).collect_view();
        view! {{heading}{rows}}.into_any()
    }
    pub fn mobile_month(self, day: CalendarDate, events: &[ScheduleEventData]) -> AnyView {
        use mobile::*;
        let c = self.cfg();
        let o = &c.o;
        let locked = c.locked();
        let mut vars = String::new();
        set(
            &mut vars,
            "--mobile-month-view-radius",
            &if o.radius.is_empty() {
                "var(--mantine-radius-default)".to_owned()
            } else {
                crate::radius(&o.radius)
            },
        );
        let columns = c.week(day).len();
        if columns < 7 {
            set(
                &mut vars,
                "--mobile-month-view-columns",
                &columns.to_string(),
            );
        }
        let calendar = self.calendar_grid(day, events, Grid::Mobile);
        let back = move |_| {
            if let Some(f) = self.cfg().o.callbacks.on_year_click {
                f.run(day);
            }
            if self.cfg().composite {
                self.change_view(ScheduleViewLevel::Year);
            }
        };
        let events = StoredValue::new(events.to_vec());
        let list = move || {
            let date = self.selected.get();
            let c = self.cfg();
            let header = self.text(
                "mobileMonthViewEventsHeader",
                MOBILE_MONTH_VIEW_EVENTS_HEADER,
                c.fmt(date, &c.o.date_header_format),
            );
            let items = events.with_value(|v| {
                self.agenda_items(
                    date,
                    &v.iter()
                        .filter(|e| !e.background && e.on_date(date))
                        .collect::<Vec<_>>(),
                    true,
                )
            });
            view! {{header}{items}}
        };
        let dir = use_direction();
        view!{<div class=c.class("mobileMonthView",MOBILE_MONTH_VIEW) style=c.css("mobileMonthView",&vars)
            data-with-week-numbers=flag(o.with_week_numbers) data-without-weekend-days=flag(columns<7)>
            <div class=c.class("mobileMonthViewHeader",MOBILE_MONTH_VIEW_HEADER)>
                <button type="button" class=button(&c.class("mobileMonthViewHeaderBackButton",MOBILE_MONTH_VIEW_HEADER_BACK_BUTTON))
                    tabindex=if locked{-1}else{0} data-static=flag(locked) on:click=back>
                    <AccordionChevron size=20. attr:style=move||format!("width:calc(1.25rem * var(--mantine-scale));height:calc(1.25rem * var(--mantine-scale));display:block;transform:rotate({}deg)",if dir.get()==Direction::Rtl{-90}else{90})/>
                    {day.year()}
                </button>
                {self.text("mobileMonthViewHeaderLabel",MOBILE_MONTH_VIEW_HEADER_LABEL,c.fmt(day,"MMMM YYYY"))}
            </div>
            <div class=c.class("mobileMonthViewCalendar",MOBILE_MONTH_VIEW_CALENDAR) data-slot-grid="mobile" data-with-weekdays=flag(o.with_week_days)>{calendar}</div>
            <div class=c.class("mobileMonthViewEventsList",MOBILE_MONTH_VIEW_EVENTS_LIST)>{list}</div>
        </div>}.into_any()
    }
    pub fn month_view(self) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let mut vars = String::new();
        if !o.radius.is_empty() {
            set(&mut vars, "--month-view-radius", &crate::radius(&o.radius));
        }
        if o.max_events_per_day != 2 {
            set(
                &mut vars,
                "--month-view-max-events",
                &o.max_events_per_day.clamp(1, 10).to_string(),
            );
        }
        if !o.with_weekend_days {
            set(
                &mut vars,
                "--month-view-columns",
                &c.week(self.date.get_untracked()).len().to_string(),
            );
        }
        let grid=self.dynamic(|m,d,e|{
            let c=m.cfg();
            let styles=Styles::default().class("root",c.class("monthViewScrollArea","")).style("root",c.css("monthViewScrollArea",""));
            let content=m.calendar_grid(d,e,Grid::Month);
            let inner=c.class("monthViewInner","");
            view!{<ScrollArea scrollbar_size="4" styles><div class=inner data-slot-grid="month">{content}</div></ScrollArea>}.into_any()
        });
        view!{<div class=c.class("monthView",mo::MONTH_VIEW) style=c.css("monthView",&vars) data-static=flag(c.locked())
            data-with-week-numbers=flag(o.with_week_numbers) data-with-weekdays=flag(o.with_week_days)
            data-without-weekend-days=flag(!o.with_weekend_days) data-slot-dragging=move||flag(self.range.with(Option::is_some))
            data-event-interaction=move||flag(self.drag.is_dragging())>{self.date_header()}{grid}</div>}.into_any()
    }
    pub fn year_view(self) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let mut vars = String::new();
        if !o.radius.is_empty() {
            set(&mut vars, "--year-view-radius", &crate::radius(&o.radius));
        }
        if !o.with_weekend_days {
            set(
                &mut vars,
                "--year-view-columns",
                &c.week(self.date.get_untracked()).len().to_string(),
            );
        }
        let months=self.dynamic(|m,day,events|{
            let c=m.cfg();let o=&c.o;let locked=c.locked();
            let months=get_months_by_quarter(day).into_iter().flatten().map(|month|{
                let grid=m.calendar_grid(month,events,Grid::Year);
                let caption=button(&c.class("yearViewMonthCaption",yr::YEAR_VIEW_MONTH_CAPTION));
                view!{<div class=c.class("yearViewMonth",yr::YEAR_VIEW_MONTH) data-slot-grid="year" data-with-week-numbers=flag(o.with_week_numbers) data-with-weekdays=flag(o.with_week_days)>
                    <button type="button" class=caption tabindex=if locked{-1}else{0} data-static=flag(locked)
                        on:click=move|_|if !locked{
                            let c=m.cfg();if let Some(f)=c.o.callbacks.on_month_click{f.run(month);}
                            if c.composite{m.change_date(month);m.change_view(ScheduleViewLevel::Month);}
                        }>{c.fmt(month,&o.month_label_format)}</button>
                    {grid}
                </div>}
            }).collect_view();
            view!{<div class=c.class("yearViewMonths",yr::YEAR_VIEW_MONTHS)>{months}</div>}.into_any()
        });
        view!{<div class=c.class("yearView",yr::YEAR_VIEW) style=c.css("yearView",&vars)
            data-without-weekend-days=flag(!o.with_weekend_days) data-static=flag(c.locked())>{self.date_header()}{months}</div>}.into_any()
    }
}
