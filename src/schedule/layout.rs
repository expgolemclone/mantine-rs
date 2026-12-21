use super::{axis::*, events::*};
use crate::dates::*;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EventOverlapMode {
    #[default]
    Columns,
    Cascade,
}
impl From<&str> for EventOverlapMode {
    fn from(v: &str) -> Self {
        if v == "cascade" {
            Self::Cascade
        } else {
            Self::Columns
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayEventPositionData {
    pub top: f64,
    pub height: f64,
    pub offset: f64,
    pub width: f64,
    pub column: usize,
    pub overlaps: usize,
}
#[derive(Clone, Debug)]
pub struct DayPositionedEventData<'a> {
    pub event: &'a ScheduleEventData,
    pub position: DayEventPositionData,
}

/// Partition by connected component, not just by pairwise overlap.
pub fn get_overlap_clusters(events: &[&ScheduleEventData]) -> Vec<Vec<usize>> {
    let mut order: Vec<usize> = (0..events.len()).collect();
    order.sort_by_key(|&i| events[i].start);
    let mut clusters: Vec<Vec<usize>> = Vec::new();
    let mut end = CalendarDateTime::MIN;
    for index in order {
        let event = events[index];
        if event.start >= end || clusters.is_empty() {
            clusters.push(Vec::new());
            end = event.end;
        }
        end = end.max(event.end);
        clusters.last_mut().unwrap().push(index);
    }
    clusters
}
pub fn apply_cascade_layout(events: &mut [DayPositionedEventData<'_>]) {
    let list = events.iter().map(|e| e.event).collect::<Vec<_>>();
    for cluster in get_overlap_clusters(&list) {
        let columns = cluster
            .iter()
            .map(|&i| events[i].position.column + 1)
            .max()
            .unwrap_or(1);
        let step = if columns > 1 {
            (40. / (columns - 1) as f64).min(20.)
        } else {
            0.
        };
        for index in cluster {
            let pos = &mut events[index].position;
            pos.overlaps = columns;
            pos.offset = step * pos.column as f64;
            pos.width = 100. - pos.offset;
        }
    }
}

pub fn position_day_events<'a>(
    events: impl IntoIterator<Item = &'a ScheduleEventData>,
    day: CalendarDate,
    axis: ScheduleTimeAxis,
    mode: EventOverlapMode,
) -> Vec<DayPositionedEventData<'a>> {
    let mut ordered = events
        .into_iter()
        .filter(|e| e.on_date(day) && is_event_in_time_range(e, axis.start, axis.end))
        .collect::<Vec<_>>();
    ordered.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| b.end.cmp(&a.end)));
    let mut ends: Vec<CalendarDateTime> = Vec::new();
    let mut out = Vec::new();
    for event in ordered {
        let (top, height) = get_day_position(event, day, axis);
        if height <= 0. && event.start != event.end {
            continue;
        }
        let column = ends
            .iter()
            .position(|&t| t <= event.start)
            .unwrap_or(ends.len());
        if column == ends.len() {
            ends.push(event.end);
        } else {
            ends[column] = event.end;
        }
        out.push(DayPositionedEventData {
            event,
            position: DayEventPositionData {
                top,
                height,
                column,
                overlaps: 1,
                offset: 0.,
                width: 100.,
            },
        });
    }
    if mode == EventOverlapMode::Cascade {
        apply_cascade_layout(&mut out);
        return out;
    }
    let mut neighbors = vec![Vec::new(); out.len()];
    for (i, a) in out.iter().enumerate() {
        for (j, b) in out.iter().enumerate().skip(i + 1) {
            if b.event.start >= a.event.end {
                break;
            }
            if is_events_overlap(a.event, b.event) {
                neighbors[i].push(j);
                neighbors[j].push(i);
            }
        }
    }
    let columns = out.iter().map(|v| v.position.column).collect::<Vec<_>>();
    let direct: Vec<_> = neighbors
        .iter()
        .enumerate()
        .map(|(i, n)| n.iter().map(|&j| columns[j]).fold(columns[i], usize::max))
        .collect();
    for (index, item) in out.iter_mut().enumerate() {
        let p = &mut item.position;
        let n = &neighbors[index];
        p.overlaps = 1 + n.iter().map(|&j| direct[j]).fold(direct[index], usize::max);
        let next = n
            .iter()
            .map(|&j| columns[j])
            .filter(|&c| c > p.column)
            .min()
            .unwrap_or(p.overlaps);
        p.width = 100. * (next - p.column) as f64 / p.overlaps as f64;
        p.offset = 100. * p.column as f64 / p.overlaps as f64;
    }
    out
}

#[derive(Clone, Debug)]
pub struct MonthEventSegment<'a> {
    pub event: &'a ScheduleEventData,
    pub row: usize,
    pub first: usize,
    pub last: usize,
    pub hanging: &'static str,
    pub clip_start: bool,
    pub clip_end: bool,
}
impl MonthEventSegment<'_> {
    pub fn offset(&self, columns: usize) -> f64 {
        100. * self.first as f64 / columns.max(1) as f64
    }
    pub fn width(&self, columns: usize) -> f64 {
        100. * (self.last - self.first + 1) as f64 / columns.max(1) as f64
    }
}
pub fn position_month_events<'a>(
    events: impl IntoIterator<Item = &'a ScheduleEventData>,
    days: &[CalendarDate],
    max_rows: usize,
) -> Vec<MonthEventSegment<'a>> {
    pack_calendar_events(
        events.into_iter().map(|e| (e, e.background)),
        days,
        max_rows,
    )
}

pub(super) fn pack_calendar_events<'a>(
    events: impl IntoIterator<Item = (&'a ScheduleEventData, bool)>,
    days: &[CalendarDate],
    max_rows: usize,
) -> Vec<MonthEventSegment<'a>> {
    if days.is_empty() || max_rows == 0 {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut occupancy = vec![HashSet::new(); days.len()];
    for (event, background) in events {
        let mut col = 0;
        while col < days.len() {
            if !event.on_date(days[col]) {
                col += 1;
                continue;
            }
            let row = if background {
                Some(0)
            } else {
                (0..max_rows).find(|n| !occupancy[col].contains(n))
            };
            let Some(row) = row else {
                col += 1;
                continue;
            };
            let first = col;
            while col < days.len()
                && event.on_date(days[col])
                && (col == first || days[col] - days[col - 1] == chrono::Duration::days(1))
                && (background || !occupancy[col].contains(&row))
            {
                if !background {
                    occupancy[col].insert(row);
                }
                col += 1;
            }
            let last = col - 1;
            let before = event.start.date() < days[first];
            let after = event.end_day() > days[last];
            let hanging = match (first == 0 && before, last == days.len() - 1 && after) {
                (true, true) => "both",
                (true, false) => "start",
                (false, true) => "end",
                _ => "none",
            };
            result.push(MonthEventSegment {
                event,
                row,
                first,
                last,
                hanging,
                clip_start: first != 0 && before,
                clip_end: last + 1 < days.len() && after,
            });
        }
    }
    result
}
