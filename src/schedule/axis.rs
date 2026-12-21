use super::{controls::ResizeEdge, events::*};
use crate::dates::*;
use chrono::{Datelike, Duration, Timelike};

pub(super) fn end_of_day() -> ClockTime {
    ClockTime::from_hms_opt(23, 59, 59).unwrap()
}
pub fn parse_time_string(time: &str) -> Option<ClockTime> {
    parse_time(time)
}
pub fn to_time_string(time: ClockTime) -> String {
    time.format("%H:%M:%S").to_string()
}
pub fn add_minutes_to_time(time: ClockTime, minutes: i32) -> String {
    let seconds = time.num_seconds_from_midnight() as i64 + minutes as i64 * 60;
    format!(
        "{:02}:{:02}:{:02}",
        seconds.div_euclid(3600),
        seconds.rem_euclid(3600) / 60,
        seconds.rem_euclid(60)
    )
}
pub fn get_weekdays_names(locale: &str, format: &str, first: u32) -> [String; 7] {
    let start = get_start_of_week(today(), first);
    std::array::from_fn(|i| format_date(start + Duration::days(i as i64), format, locale))
}
pub fn get_week_number(week: CalendarDate) -> u32 {
    week.iso_week().week()
}
pub fn is_after_min_date(day: CalendarDate, min: Option<CalendarDate>) -> bool {
    min.is_none_or(|d| day >= d)
}
pub fn is_before_max_date(day: CalendarDate, max: Option<CalendarDate>) -> bool {
    max.is_none_or(|d| day <= d)
}
pub fn get_months_by_quarter(year: CalendarDate) -> [[CalendarDate; 3]; 4] {
    let start = year_start(year);
    std::array::from_fn(|q| std::array::from_fn(|i| shift_month(start, (q * 3 + i) as i32)))
}
pub fn get_months_list(locale: &str, format: &str) -> [String; 12] {
    let start = year_start(today());
    std::array::from_fn(|i| format_date(shift_month(start, i as i32), format, locale))
}
pub fn get_years_list(start: i32, end: i32) -> Vec<i32> {
    (start..=end).collect()
}
pub fn next_week(d: CalendarDate) -> CalendarDate {
    d + Duration::weeks(1)
}
pub fn previous_week(d: CalendarDate) -> CalendarDate {
    d - Duration::weeks(1)
}
pub fn get_hidden_weekend_columns(first: u32, weekend: &[u32], show: bool) -> Vec<usize> {
    (0..7)
        .filter(|i| !show && weekend.contains(&((first + *i as u32) % 7)))
        .collect()
}
pub fn get_visible_week_days(
    days: &[CalendarDate],
    weekend: &[u32],
    show: bool,
) -> Vec<CalendarDate> {
    days.iter()
        .copied()
        .filter(|d| show || !weekend.contains(&day_of_week(*d)))
        .collect()
}
pub fn get_week_days(
    day: CalendarDate,
    first: u32,
    weekend: &[u32],
    show: bool,
) -> Vec<CalendarDate> {
    let first = get_start_of_week(day, first);
    let days: [CalendarDate; 7] = std::array::from_fn(|i| first + Duration::days(i as i64));
    get_visible_week_days(&days, weekend, show)
}
pub fn get_month_range(
    day: CalendarDate,
    first: u32,
    outside: bool,
    consistent: bool,
) -> [CalendarDate; 2] {
    if !outside {
        return [month_start(day), DateUnit::Month.end(day, first)];
    }
    let weeks = get_month_days(day, first, consistent);
    [weeks[0][0], weeks.last().unwrap()[6]]
}
pub fn clamp_interval_minutes(interval: u32) -> u32 {
    let n = interval.clamp(1, 1440);
    if 60_u32.is_multiple_of(n) || n.is_multiple_of(60) {
        n
    } else {
        60
    }
}
pub fn clamp_slot_label_interval(label: u32, interval: u32) -> u32 {
    let interval = clamp_interval_minutes(interval);
    let label = clamp_interval_minutes(if label == 0 { 60 } else { label });
    let mut n = label.div_ceil(interval) * interval;
    while n < 1440 && clamp_interval_minutes(n) != n {
        n += interval;
    }
    n.min(1440)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeInterval {
    pub start_time: ClockTime,
    pub end_time: ClockTime,
    pub duration: u32,
    pub is_hour_start: bool,
    pub is_label_start: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotLabelGroup {
    pub start_time: ClockTime,
    pub end_time: ClockTime,
    pub slots_count: usize,
    pub is_hour_start: bool,
    pub is_label_start: bool,
}
pub fn get_day_time_intervals(
    start: ClockTime,
    end: ClockTime,
    interval: u32,
    label: u32,
) -> Vec<TimeInterval> {
    let step = clamp_interval_minutes(interval) * 60;
    let label = clamp_slot_label_interval(label, interval) * 60;
    let start = start.num_seconds_from_midnight();
    let end = end.num_seconds_from_midnight();
    let origin = if (start % label).is_multiple_of(step) {
        0
    } else {
        start
    };
    (start..end)
        .step_by(step as usize)
        .map(|t| {
            let next = (t + step).min(end);
            TimeInterval {
                start_time: ClockTime::from_num_seconds_from_midnight_opt(t, 0).unwrap(),
                end_time: ClockTime::from_num_seconds_from_midnight_opt(next, 0).unwrap(),
                duration: next - t,
                is_hour_start: t % 3600 == 0,
                is_label_start: (t - origin) % label == 0,
            }
        })
        .collect()
}
pub fn get_slot_label_groups(intervals: &[TimeInterval]) -> Vec<SlotLabelGroup> {
    let mut groups: Vec<SlotLabelGroup> = Vec::new();
    for slot in intervals {
        if let Some(group) = groups.last_mut()
            && !slot.is_label_start
        {
            group.end_time = slot.end_time;
            group.slots_count += 1;
        } else {
            groups.push(SlotLabelGroup {
                start_time: slot.start_time,
                end_time: slot.end_time,
                slots_count: 1,
                is_label_start: slot.is_label_start,
                is_hour_start: slot.is_hour_start,
            });
        }
    }
    groups
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScheduleTimeAxis {
    pub start: ClockTime,
    pub end: ClockTime,
    pub interval_minutes: u32,
    pub label_interval: u32,
}
impl Default for ScheduleTimeAxis {
    fn default() -> Self {
        Self {
            start: ClockTime::MIN,
            end: end_of_day(),
            interval_minutes: 60,
            label_interval: 60,
        }
    }
}
impl ScheduleTimeAxis {
    pub fn new(start: &str, end: &str, interval_minutes: u32) -> Option<Self> {
        let start = parse_time(start)?;
        let end = parse_time(end)?;
        (start < end).then_some(Self {
            start,
            end,
            interval_minutes: clamp_interval_minutes(interval_minutes),
            label_interval: 60,
        })
    }
    pub fn slots(self) -> Vec<TimeInterval> {
        get_day_time_intervals(
            self.start,
            self.end,
            self.interval_minutes,
            self.label_interval,
        )
    }
    pub fn seconds(self) -> u32 {
        let step = clamp_interval_minutes(self.interval_minutes) * 60;
        let duration = (self.end - self.start).num_seconds().max(1) as u32;
        duration.div_ceil(step) * step
    }
}
pub fn get_current_time_position(time: ClockTime, axis: Option<ScheduleTimeAxis>) -> f64 {
    if let Some(axis) = axis {
        (time - axis.start).num_seconds() as f64 * 100. / axis.seconds() as f64
    } else {
        (time.num_seconds_from_midnight() / 60) as f64 * 100. / 1440.
    }
}
pub fn is_in_time_range(time: ClockTime, start: ClockTime, end: ClockTime) -> bool {
    time > start && time < end
}
pub fn get_day_position(
    event: &ScheduleEventData,
    day: CalendarDate,
    axis: ScheduleTimeAxis,
) -> (f64, f64) {
    let start = day.and_time(axis.start);
    let end = day.and_time(axis.end);
    let before = (event.start.max(start) - start).num_seconds();
    let span = (event.end.min(end) - event.start.max(start))
        .num_seconds()
        .max(0);
    let factor = 100. / axis.seconds() as f64;
    (before as f64 * factor, span as f64 * factor)
}
pub fn get_time_axis_event_style(start: f64, span: f64, vertical: bool, min_size: f64) -> String {
    let (a, b, c) = if vertical {
        ("top", "bottom", "min-height")
    } else {
        ("left", "right", "min-width")
    };
    format!(
        "{a}:{start}%;{b}:{}%;{c}:{min_size}px;",
        100. - start - span
    )
}
pub fn get_day_relative_percent(x: f64, left: f64, width: f64, index: usize, count: usize) -> f64 {
    if width <= 0. || count == 0 {
        return 0.;
    }
    (((x - left) * count as f64 / width - index as f64) * 100.).clamp(0., 100.)
}
pub fn get_index_from_drag_point(bounds: &[(f64, f64)], x: f64) -> Option<usize> {
    if x < bounds.first()?.0 {
        return Some(0);
    }
    if x > bounds.last()?.1 {
        return Some(bounds.len() - 1);
    }
    bounds
        .iter()
        .position(|&(left, right)| left <= x && x <= right)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BusinessHoursState {
    None,
    Inside,
    Outside,
    Partial { from: f64, to: f64 },
}
impl BusinessHoursState {
    pub fn css(self) -> String {
        if let Self::Partial { from, to } = self {
            format!("--business-hours-from:{from:.2}%;--business-hours-to:{to:.2}%;")
        } else {
            String::new()
        }
    }
}
pub fn get_business_hours_state(
    start: ClockTime,
    end: ClockTime,
    hours: Option<[ClockTime; 2]>,
    highlight: bool,
) -> BusinessHoursState {
    use BusinessHoursState::*;
    if !highlight {
        return None;
    }
    let Some([a, b]) = hours else {
        return Outside;
    };
    if end <= start {
        return if a <= start && start < b {
            Inside
        } else {
            Outside
        };
    }
    if start >= b || end <= a {
        return Outside;
    }
    if start >= a && end <= b {
        return Inside;
    }
    let factor = 100. / (end - start).num_seconds() as f64;
    Partial {
        from: (start.max(a) - start).num_seconds() as f64 * factor,
        to: (end.min(b) - start).num_seconds() as f64 * factor,
    }
}
pub fn get_business_hours_mod(state: BusinessHoursState) -> [bool; 3] {
    [
        state == BusinessHoursState::Inside,
        state == BusinessHoursState::Outside,
        matches!(state, BusinessHoursState::Partial { .. }),
    ]
}

pub fn calculate_month_resize_dates(
    event: &ScheduleEventData,
    edge: ResizeEdge,
    target: CalendarDate,
) -> ScheduleEventData {
    let mut next = event.clone();
    match edge {
        ResizeEdge::Start => {
            next.start = target.min(event.end_day()).and_time(event.start.time());
            if next.start >= event.end {
                next.start -= Duration::days(1);
            }
        }
        ResizeEdge::End => {
            next.end = target.max(event.start.date()).and_time(event.end.time());
            // An end at midnight belongs to the following day.
            if event.end.time() == ClockTime::MIN || next.end <= event.start {
                next.end += Duration::days(1);
            }
        }
    }
    next
}

pub fn calculate_resize_time(
    event: &ScheduleEventData,
    edge: ResizeEdge,
    fraction: f64,
    axis: ScheduleTimeAxis,
    snap: Option<u32>,
) -> ScheduleEventData {
    let day = event.start.date();
    let step = i64::from(clamp_interval_minutes(
        snap.unwrap_or(axis.interval_minutes),
    )) * 60;
    let origin = day.and_time(ClockTime::MIN);
    let start = (day.and_time(axis.start) - origin).num_seconds();
    let end = (day.and_time(axis.end) - origin).num_minutes() * 60;
    let seconds = start as f64 + fraction.clamp(0., 1.) * f64::from(axis.seconds());
    let snapped = (seconds / step as f64).round() as i64 * step;
    let mut next = event.clone();
    match edge {
        ResizeEdge::Start => {
            let finish = (event.end - origin).num_seconds().min(end);
            let latest = (finish - step).div_euclid(step) * step;
            next.start = origin + Duration::seconds(snapped.min(latest).max(start));
        }
        ResizeEdge::End => {
            let begin = (event.start - origin).num_seconds().max(start);
            let earliest = (begin + 2 * step - 1).div_euclid(step) * step;
            next.end = origin + Duration::seconds(snapped.max(earliest).min(end));
        }
    }
    next
}

pub fn calculate_month_drop_date(
    event: &ScheduleEventData,
    day: CalendarDate,
) -> ScheduleEventData {
    event.moved_to(day.and_time(event.start.time()))
}
pub fn calculate_drop_time(
    event: &ScheduleEventData,
    target: CalendarDateTime,
    fraction: f64,
    axis: ScheduleTimeAxis,
    snap: Option<u32>,
) -> ScheduleEventData {
    let minutes = f64::from(target.time().num_seconds_from_midnight() / 60)
        + fraction * f64::from(clamp_interval_minutes(axis.interval_minutes));
    let minutes = if let Some(step) = snap {
        let step = clamp_interval_minutes(step);
        let first = axis.start.num_seconds_from_midnight() / 60;
        let last = axis.end.num_seconds_from_midnight() / 60;
        let min = first.div_ceil(step) * step;
        let max = last.saturating_sub(1) / step * step;
        if min > max {
            first as f64
        } else {
            ((minutes / step as f64).round() * step as f64).clamp(min as f64, max as f64)
        }
    } else {
        minutes.round()
    };
    event.moved_to(target.date().and_time(ClockTime::MIN) + Duration::minutes(minutes as i64))
}
