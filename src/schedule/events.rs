use crate::dates::*;
use chrono::{Duration, TimeZone};
use rrule::{RRule, RRuleSet, Tz, Unvalidated};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub const DEFAULT_EXPANSION_LIMIT: u16 = 2000;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ScheduleRecurrenceData {
    pub rrule: String,
    pub exdate: Vec<CalendarDateTime>,
    pub dtstart: Option<CalendarDateTime>,
}
impl ScheduleRecurrenceData {
    pub fn new(rule: impl Into<String>) -> Self {
        Self {
            rrule: rule.into(),
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecurringInstanceMeta {
    pub recurring_event_id: String,
    pub recurrence_id: CalendarDateTime,
    pub original_start: CalendarDateTime,
    pub original_end: CalendarDateTime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleEventData {
    pub id: String,
    pub title: String,
    pub start: CalendarDateTime,
    pub end: CalendarDateTime,
    pub color: String,
    pub variant: String,
    pub background: bool,
    pub payload: Value,
    pub resource_id: Option<String>,
    pub recurrence: Option<ScheduleRecurrenceData>,
    pub recurring_instance: Option<RecurringInstanceMeta>,
}
impl ScheduleEventData {
    pub fn new(
        id: impl ToString,
        title: impl Into<String>,
        start: CalendarDateTime,
        end: CalendarDateTime,
        color: impl Into<String>,
    ) -> Self {
        Self {
            id: id.to_string(),
            title: title.into(),
            start,
            end,
            color: color.into(),
            variant: "light".into(),
            background: false,
            payload: Value::Null,
            resource_id: None,
            recurrence: None,
            recurring_instance: None,
        }
    }
    pub fn all_day(
        id: impl ToString,
        title: impl Into<String>,
        day: CalendarDate,
        color: impl Into<String>,
    ) -> Self {
        let start = day.and_time(ClockTime::MIN);
        Self::new(id, title, start, start + Duration::days(1), color)
    }
    pub fn resource(mut self, id: impl ToString) -> Self {
        self.resource_id = Some(id.to_string());
        self
    }
    pub fn recurring(mut self, rule: ScheduleRecurrenceData) -> Self {
        self.recurrence = Some(rule);
        self
    }
    pub fn background(mut self) -> Self {
        self.background = true;
        self
    }
    pub fn variant(mut self, v: impl Into<String>) -> Self {
        self.variant = v.into();
        self
    }
    pub fn with_payload(mut self, payload: Value) -> Self {
        self.payload = payload;
        self
    }
    pub fn duration(&self) -> Duration {
        self.end - self.start
    }
    pub fn end_day(&self) -> CalendarDate {
        if self.end.time() == ClockTime::MIN && self.end > self.start {
            self.end.date() - Duration::days(1)
        } else {
            self.end.date()
        }
    }
    pub fn on_date(&self, date: CalendarDate) -> bool {
        self.start.date() <= date && self.end_day() >= date
    }
    pub fn spans_whole_days(&self) -> bool {
        self.start.time() == ClockTime::MIN
            && (self.end.time() == ClockTime::MIN || self.end.time() == super::axis::end_of_day())
    }
    pub fn moved_to(&self, start: CalendarDateTime) -> Self {
        Self {
            start,
            end: start + self.duration(),
            ..self.clone()
        }
    }
    pub fn instance(&self, start: CalendarDateTime) -> Self {
        let mut event = self.moved_to(start);
        event.recurrence = None;
        event.id = format!("{}::{}", self.id, to_date_time_string(start));
        event.recurring_instance = Some(RecurringInstanceMeta {
            recurring_event_id: self.id.clone(),
            recurrence_id: start,
            original_start: start,
            original_end: event.end,
        });
        event
    }
    fn occurrence_id(&self) -> Option<(&str, CalendarDateTime)> {
        self.recurring_instance
            .as_ref()
            .map(|m| (m.recurring_event_id.as_str(), m.recurrence_id))
    }
}

pub fn validate_event(event: &ScheduleEventData) -> Result<(), String> {
    if event.end < event.start {
        Err(format!(
            "Event end date is before start date for event id: {}",
            event.id
        ))
    } else {
        Ok(())
    }
}
pub fn sort_events(events: &mut [ScheduleEventData]) {
    events.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| b.end.cmp(&a.end)));
}
pub fn is_all_day_event(e: &ScheduleEventData, day: CalendarDate) -> bool {
    e.start == day.and_time(ClockTime::MIN) && matches!(e.duration().num_seconds(), 86399 | 86400)
}
pub fn is_multiday_event(e: &ScheduleEventData) -> bool {
    e.end_day() > e.start.date()
}
pub fn is_events_overlap(a: &ScheduleEventData, b: &ScheduleEventData) -> bool {
    a.start < b.end && b.start < a.end
}
pub fn is_within_week(event: &ScheduleEventData, week: CalendarDate, first: u32) -> bool {
    let start = get_start_of_week(week, first).and_time(ClockTime::MIN);
    event.start < start + Duration::weeks(1) && event.end > start
}
pub fn is_event_in_time_range(event: &ScheduleEventData, start: ClockTime, end: ClockTime) -> bool {
    let day = event.start.date();
    is_multiday_event(event)
        || is_all_day_event(event, day)
        || event.end > day.and_time(start) && event.start < day.and_time(end)
}
pub fn get_visible_events(total: usize, max: usize) -> (usize, usize) {
    let visible = if total > max {
        max.saturating_sub(1)
    } else {
        total
    };
    (visible, total - visible)
}

pub fn expand_recurring_events(
    events: &[ScheduleEventData],
    start: CalendarDateTime,
    end: CalendarDateTime,
    limit: u16,
) -> Vec<ScheduleEventData> {
    if end < start {
        return Vec::new();
    }
    let inside =
        |e: &ScheduleEventData| e.start <= end && e.end >= start && validate_event(e).is_ok();
    let mut out = Vec::new();
    let mut replacements = HashMap::new();
    for e in events {
        if let Some(id) = e.occurrence_id() {
            replacements.insert(id, e);
        } else if e.recurrence.is_none() && inside(e) {
            out.push(e.clone());
        }
    }
    // Preserve wall-clock time across DST changes: recurrence arithmetic is in a floating timezone.
    let wall = |dt: CalendarDateTime| Tz::UTC.from_utc_datetime(&dt);
    if limit > 0 {
        for e in events {
            let Some(series) = &e.recurrence else {
                continue;
            };
            if validate_event(e).is_err() {
                continue;
            }
            let dtstart = wall(series.dtstart.unwrap_or(e.start));
            let source = series.rrule.trim();
            let rule = source
                .lines()
                .find_map(|l| l.trim().strip_prefix("RRULE:"))
                .unwrap_or(source);
            let Ok(parsed) = rule
                .parse::<RRule<Unvalidated>>()
                .and_then(|rule| rule.validate(dtstart))
            else {
                continue;
            };
            let from = start
                .checked_sub_signed(e.duration())
                .unwrap_or(CalendarDateTime::MIN);
            let dates = RRuleSet::new(dtstart)
                .rrule(parsed)
                .after(wall(from))
                .before(wall(end))
                .all(limit)
                .dates;
            let excluded: HashSet<_> = series.exdate.iter().copied().collect();
            for instant in dates {
                let at = instant.naive_utc();
                if excluded.contains(&at) {
                    continue;
                }
                if let Some(replacement) = replacements.remove(&(e.id.as_str(), at)) {
                    if inside(replacement) {
                        out.push(replacement.clone());
                    }
                } else {
                    out.push(e.instance(at));
                }
            }
        }
    }
    // Overrides may move an occurrence into the window from outside it.
    for e in events {
        if let Some(id) = e.occurrence_id()
            && replacements.get(&id).is_some_and(|v| std::ptr::eq(*v, e))
            && inside(e)
        {
            out.push(e.clone());
        }
    }
    out
}

pub fn event_conflicts<'a>(
    candidate: &ScheduleEventData,
    events: &'a [ScheduleEventData],
    by_resource: bool,
) -> Vec<&'a ScheduleEventData> {
    events
        .iter()
        .filter(|e| {
            !e.background
                && e.id != candidate.id
                && (candidate.occurrence_id().is_none()
                    || candidate.occurrence_id() != e.occurrence_id())
                && (!by_resource || e.resource_id == candidate.resource_id)
                && candidate.spans_whole_days() == e.spans_whole_days()
                && is_events_overlap(candidate, e)
        })
        .collect()
}
pub fn is_event_placement_allowed(
    candidate: &ScheduleEventData,
    events: &[ScheduleEventData],
    by_resource: bool,
) -> bool {
    event_conflicts(candidate, events, by_resource).is_empty()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleResourceData {
    pub id: String,
    pub label: String,
    pub color: String,
    pub payload: Value,
}
impl ScheduleResourceData {
    pub fn new(id: impl ToString, label: impl Into<String>) -> Self {
        Self {
            id: id.to_string(),
            label: label.into(),
            color: String::new(),
            payload: Value::Null,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleResourceGroup {
    pub label: String,
    pub resource_ids: Vec<String>,
}
impl ScheduleResourceGroup {
    pub fn new(label: impl Into<String>, ids: impl IntoIterator<Item = impl ToString>) -> Self {
        Self {
            label: label.into(),
            resource_ids: ids.into_iter().map(|id| id.to_string()).collect(),
        }
    }
}
#[derive(Clone, Debug)]
pub struct OrderedResource<'a> {
    pub resource: &'a ScheduleResourceData,
    pub group: Option<&'a ScheduleResourceGroup>,
    pub index: usize,
    pub count: usize,
}
impl OrderedResource<'_> {
    pub fn position(&self) -> Option<&'static str> {
        self.group.map(|_| {
            if self.count == 1 {
                "only"
            } else if self.index == 0 {
                "first"
            } else if self.index + 1 == self.count {
                "last"
            } else {
                "middle"
            }
        })
    }
}
pub fn get_group_to_resource_id_map(
    resources: &[ScheduleResourceData],
) -> HashMap<&str, &ScheduleResourceData> {
    resources.iter().map(|r| (r.id.as_str(), r)).collect()
}
pub fn get_ordered_resources<'a>(
    resources: &'a [ScheduleResourceData],
    groups: &'a [ScheduleResourceGroup],
) -> Vec<OrderedResource<'a>> {
    let mut map = get_group_to_resource_id_map(resources);
    let mut result = Vec::with_capacity(resources.len());
    for group in groups {
        let members = group
            .resource_ids
            .iter()
            .filter_map(|id| map.remove(id.as_str()))
            .collect::<Vec<_>>();
        let count = members.len();
        result.extend(
            members
                .into_iter()
                .enumerate()
                .map(|(index, resource)| OrderedResource {
                    resource,
                    group: Some(group),
                    index,
                    count,
                }),
        );
    }
    result.extend(
        resources
            .iter()
            .filter(|r| map.contains_key(r.id.as_str()))
            .map(|resource| OrderedResource {
                resource,
                group: None,
                index: 0,
                count: 1,
            }),
    );
    result
}
