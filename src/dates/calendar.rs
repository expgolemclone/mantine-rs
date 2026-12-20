use super::{controls::*, values::*};
use crate::{classes as c, dom, theme::*};
use chrono::{Datelike, Duration};
use leptos::{
    attr, ev,
    prelude::*,
    tachys::{
        html::{attribute::custom::custom_attribute, event::on},
        view::add_attr::AddAnyAttr,
    },
};
use std::sync::Arc;
use wasm_bindgen::JsCast;
use web_sys::{Element, KeyboardEvent};

/// Split a mixed property map at the calendar boundary. Accepts both JSX and Rust spellings.
pub fn pick_calendar_props<K: AsRef<str>, V>(
    properties: impl IntoIterator<Item = (K, V)>,
) -> (Vec<(K, V)>, Vec<(K, V)>) {
    properties.into_iter().partition(|(key, _)| {
        let name = key.as_ref().replace('_', "").to_ascii_lowercase();
        matches!(
            name.as_str(),
            "maxlevel"
                | "minlevel"
                | "defaultlevel"
                | "level"
                | "onlevelchange"
                | "nexticon"
                | "previousicon"
                | "date"
                | "defaultdate"
                | "ondatechange"
                | "numberofcolumns"
                | "columnstoscroll"
                | "arialabels"
                | "nextlabel"
                | "previouslabel"
                | "onyearselect"
                | "onmonthselect"
                | "onyearmouseenter"
                | "onmonthmouseenter"
                | "onnextmonth"
                | "onpreviousmonth"
                | "onnextyear"
                | "onpreviousyear"
                | "onnextdecade"
                | "onpreviousdecade"
                | "withcellspacing"
                | "highlighttoday"
                | "withnativelevelselect"
                | "yearsselectrange"
                | "updatedateonyearselect"
                | "updatedateonmonthselect"
                | "setdateref"
                | "setlevelref"
                | "withweeknumbers"
                | "headercontrolsorder"
                | "withweekcontrols"
                | "getweekcontrolprops"
                | "firstdayofweek"
                | "weekdayformat"
                | "weekenddays"
                | "getdayprops"
                | "excludedate"
                | "renderday"
                | "hideoutsidedates"
                | "hideweekdays"
                | "getdayarialabel"
                | "monthlabelformat"
                | "monthslistformat"
                | "getmonthcontrolprops"
                | "yearlabelformat"
                | "yearslistformat"
                | "getyearcontrolprops"
                | "decadelabelformat"
                | "allowsingledateinrange"
                | "allowdeselect"
                | "mindate"
                | "maxdate"
                | "locale"
        )
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarEdge {
    Previous,
    Next,
}

/// Navigate a calendar grid across adjacent tables, skipping disabled and outside cells.
/// A returned edge lets the caller turn the page and continue in the same column.
pub fn handle_control_key_down(event: &KeyboardEvent, root: &Element) -> Option<CalendarEdge> {
    let current = event
        .target()?
        .dyn_into::<Element>()
        .ok()?
        .closest("[data-date]")
        .ok()??;
    let horizontal = match event.key().as_str() {
        "ArrowLeft" | "ArrowRight" => true,
        "ArrowUp" | "ArrowDown" => false,
        _ => return None,
    };
    let forward = matches!(event.key().as_str(), "ArrowDown" | "ArrowRight")
        ^ (horizontal && dom::rtl(&current));
    event.prevent_default();
    let selector = if current.has_attribute("data-week-control") {
        "[data-week-control]"
    } else {
        "[data-date]:not([data-week-control])"
    };
    let rows = root.query_selector_all("tbody > tr").ok()?;
    let mut cells = Vec::new();
    let mut col = None;
    for i in 0..rows.length() {
        let row = rows.item(i)?.dyn_into::<Element>().ok()?;
        let buttons = row.query_selector_all(selector).ok()?;
        for j in 0..buttons.length() {
            let button = buttons.item(j)?.dyn_into::<Element>().ok()?;
            if button == current {
                col = Some(j);
            }
            cells.push((j, button));
        }
    }
    let col = col?;
    if !forward {
        cells.reverse();
    }
    let mut after = false;
    for (j, button) in cells {
        if button == current {
            after = true;
            continue;
        }
        if after
            && (horizontal || j == col)
            && !button
                .matches(":disabled,[data-outside],[data-hidden]")
                .unwrap_or(true)
        {
            dom::focus(&button);
            return None;
        }
    }
    Some(if forward {
        CalendarEdge::Next
    } else {
        CalendarEdge::Previous
    })
}

#[derive(Clone)]
pub struct DatePreset<T = CalendarDate> {
    pub label: String,
    pub value: DatesValue<T>,
}
impl<T> DatePreset<T> {
    pub fn new(label: impl Into<String>, value: impl Into<DatesValue<T>>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

#[derive(Clone)]
pub struct CalendarOptions {
    pub first_day_of_week: Option<u32>,
    pub weekend_days: Option<Vec<u32>>,
    pub locale: String,
    pub consistent_weeks: Option<bool>,
    pub weekday_format: String,
    pub weekday_formatter: Option<Callback<CalendarDate, String>>,
    pub month_label_format: String,
    pub year_label_format: String,
    pub decade_label_format: String,
    pub years_list_format: String,
    pub months_list_format: String,
    pub quarters_list_format: String,
    pub get_day_aria_label: Option<Callback<CalendarDate, String>>,
    pub get_day_props: Option<Callback<CalendarDate, DayOptions>>,
    pub get_month_control_props: Option<Callback<CalendarDate, DayOptions>>,
    pub get_year_control_props: Option<Callback<CalendarDate, DayOptions>>,
    pub get_quarter_control_props: Option<Callback<CalendarDate, DayOptions>>,
    pub render_day: Option<Callback<CalendarDate, AnyView>>,
    pub exclude_date: Option<Callback<CalendarDate, bool>>,
    pub min_date: Option<CalendarDate>,
    pub max_date: Option<CalendarDate>,
    pub hide_outside_dates: Option<bool>,
    pub hide_weekdays: bool,
    pub with_week_numbers: bool,
    pub with_cell_spacing: bool,
    pub highlight_today: bool,
    pub full_width: bool,
    pub is_static: bool,
    pub next_icon: Option<ViewFn>,
    pub previous_icon: Option<ViewFn>,
    pub previous_label: String,
    pub next_label: String,
    pub level_control_aria_label: String,
    pub header_controls_order: [HeaderControl; 3],
    pub with_native_level_select: bool,
    pub years_select_range: Option<[i32; 2]>,
    pub number_of_columns: usize,
    pub columns_to_scroll: Option<usize>,
    pub enable_keyboard_navigation: bool,
    pub prevent_focus: bool,
    pub min_level: CalendarLevel,
    pub max_level: CalendarLevel,
    pub on_next: Option<Callback<CalendarDate>>,
    pub on_previous: Option<Callback<CalendarDate>>,
    pub on_year_select: Option<Callback<CalendarDate>>,
    pub on_month_select: Option<Callback<CalendarDate>>,
    pub on_quarter_select: Option<Callback<CalendarDate>>,
    pub on_day_click: Option<Callback<CalendarDate>>,
    pub on_hover: Option<Callback<CalendarDate>>,
    pub on_level_change: Option<Callback<CalendarLevel>>,
    pub on_date_change: Option<Callback<CalendarDate>>,
    pub with_previous: bool,
    pub with_next: bool,
    pub previous_disabled: Option<bool>,
    pub next_disabled: Option<bool>,
    pub has_next_level: Option<bool>,
    pub on_level_click: Option<Callback<()>>,
    pub on_preset_select: Option<Callback<usize>>,
}
impl Default for CalendarOptions {
    fn default() -> Self {
        Self {
            first_day_of_week: None,
            weekend_days: None,
            locale: String::new(),
            consistent_weeks: None,
            weekday_format: "dd".into(),
            weekday_formatter: None,
            month_label_format: "MMMM YYYY".into(),
            year_label_format: "YYYY".into(),
            decade_label_format: "YYYY".into(),
            years_list_format: "YYYY".into(),
            months_list_format: "MMM".into(),
            quarters_list_format: "[Q]Q".into(),
            get_day_aria_label: None,
            get_day_props: None,
            get_month_control_props: None,
            get_year_control_props: None,
            get_quarter_control_props: None,
            render_day: None,
            exclude_date: None,
            min_date: None,
            max_date: None,
            hide_outside_dates: None,
            hide_weekdays: false,
            with_week_numbers: false,
            with_cell_spacing: true,
            highlight_today: false,
            full_width: false,
            is_static: false,
            next_icon: None,
            previous_icon: None,
            previous_label: String::new(),
            next_label: String::new(),
            level_control_aria_label: String::new(),
            header_controls_order: HEADER_CONTROLS,
            with_native_level_select: false,
            years_select_range: None,
            number_of_columns: 1,
            columns_to_scroll: None,
            enable_keyboard_navigation: true,
            prevent_focus: false,
            min_level: CalendarLevel::Month,
            max_level: CalendarLevel::Decade,
            on_next: None,
            on_previous: None,
            on_year_select: None,
            on_month_select: None,
            on_quarter_select: None,
            on_day_click: None,
            on_hover: None,
            on_level_change: None,
            on_date_change: None,
            with_previous: true,
            with_next: true,
            previous_disabled: None,
            next_disabled: None,
            has_next_level: None,
            on_level_click: None,
            on_preset_select: None,
        }
    }
}
impl CalendarOptions {
    pub(super) fn settings(&self) -> DatesSettings {
        let mut settings = (*use_dates_context()).clone();
        if let Some(first) = self.first_day_of_week {
            settings.first_day_of_week = first % 7;
        }
        if let Some(days) = self.weekend_days.clone() {
            settings.weekend_days = days;
        }
        if !self.locale.is_empty() {
            settings.locale = self.locale.clone();
        }
        if let Some(c) = self.consistent_weeks {
            settings.consistent_weeks = c;
        }
        settings
    }
}

#[derive(Clone, Copy)]
pub(super) struct Selection {
    pub value: RwSignal<DateValue>,
    pub on_change: Option<Callback<DateValue>>,
    pub allow_deselect: bool,
    pub allow_single: bool,
    pub unit: DateUnit,
    pub selectable: bool,
}
impl Selection {
    pub fn new(
        value: Option<RwSignal<DateValue>>,
        default_value: Option<DateValue>,
        kind: DatePickerType,
        unit: DateUnit,
    ) -> Self {
        Self {
            value: value.unwrap_or_else(|| {
                RwSignal::new(default_value.unwrap_or_else(|| DateValue::empty(kind)))
            }),
            on_change: None,
            allow_deselect: false,
            allow_single: false,
            unit,
            selectable: true,
        }
    }
    pub fn set(self, value: DateValue) {
        self.value.set(value.clone());
        if let Some(f) = self.on_change {
            f.run(value);
        }
    }
    fn choose(self, date: CalendarDate, first: u32) {
        let mut value = self
            .value
            .with_untracked(|v| v.map(|d| self.unit.start(*d, first)));
        value.select(
            self.unit.start(date, first),
            self.allow_deselect,
            self.allow_single,
        );
        self.set(value);
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ViewMode {
    Calendar,
    Group,
    Level,
    List,
}
struct Config {
    options: CalendarOptions,
    settings: DatesSettings,
    size: String,
    styles: Styles,
    selector: &'static str,
    mode: ViewMode,
}
impl Config {
    fn class(&self, key: &str, base: &str) -> String {
        self.styles.classes(key, &named(base, self.selector, key))
    }
    fn css(&self, key: &str) -> String {
        self.styles.css(key, "")
    }
    fn columns(&self) -> usize {
        if matches!(self.mode, ViewMode::Level | ViewMode::List) {
            1
        } else {
            self.options.number_of_columns.max(1)
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct CalendarModel {
    config: StoredValue<Arc<Config>>,
    pub date: RwSignal<CalendarDate>,
    pub level: RwSignal<CalendarLevel>,
    selection: Selection,
    hover: RwSignal<Option<CalendarDate>>,
    cursor: RwSignal<Option<CalendarDate>>,
    root: NodeRef<leptos::html::Div>,
}
fn decade(d: CalendarDate) -> CalendarDate {
    date(d.year().div_euclid(10) * 10, 1, 1)
}
fn level_start(level: CalendarLevel, d: CalendarDate) -> CalendarDate {
    match level {
        CalendarLevel::Month => month_start(d),
        CalendarLevel::Year => year_start(d),
        CalendarLevel::Decade => decade(d),
    }
}
fn level_step(level: CalendarLevel) -> i32 {
    match level {
        CalendarLevel::Month => 1,
        CalendarLevel::Year => 12,
        CalendarLevel::Decade => 120,
    }
}
pub(super) fn minimum_level(unit: DateUnit) -> CalendarLevel {
    match unit {
        DateUnit::Year => CalendarLevel::Decade,
        DateUnit::Month | DateUnit::Quarter => CalendarLevel::Year,
        _ => CalendarLevel::Month,
    }
}
impl CalendarModel {
    pub fn new(
        mut options: CalendarOptions,
        size: String,
        styles: Styles,
        selector: &'static str,
        mode: ViewMode,
        date: RwSignal<CalendarDate>,
        level: RwSignal<CalendarLevel>,
        selection: Selection,
    ) -> Self {
        options.min_level = options.min_level.max(minimum_level(selection.unit));
        options.max_level = options.max_level.max(options.min_level);
        let settings = options.settings();
        let config = Config {
            settings,
            options,
            size,
            styles: styles.resolve(selector),
            selector,
            mode,
        };
        Self {
            config: StoredValue::new(Arc::new(config)),
            date,
            level,
            selection,
            hover: RwSignal::new(None),
            cursor: RwSignal::new(None),
            root: NodeRef::new(),
        }
    }
    fn active_level(self) -> CalendarLevel {
        let c = self.config.get_value();
        self.level
            .get()
            .clamp(c.options.min_level, c.options.max_level)
    }
    fn unit(self, level: CalendarLevel) -> DateUnit {
        match level {
            CalendarLevel::Month if self.selection.unit == DateUnit::Week => DateUnit::Week,
            CalendarLevel::Month => DateUnit::Day,
            CalendarLevel::Year if self.selection.unit == DateUnit::Quarter => DateUnit::Quarter,
            CalendarLevel::Year => DateUnit::Month,
            CalendarLevel::Decade => DateUnit::Year,
        }
    }
    fn custom(self, day: CalendarDate, unit: DateUnit) -> DayOptions {
        let cfg = self.config.get_value();
        let o = &cfg.options;
        match unit {
            DateUnit::Month => o.get_month_control_props,
            DateUnit::Year => o.get_year_control_props,
            DateUnit::Quarter => o.get_quarter_control_props,
            _ => o.get_day_props,
        }
        .map(|f| f.run(day))
        .unwrap_or_default()
    }
    fn disabled(self, day: CalendarDate, unit: DateUnit) -> bool {
        let cfg = self.config.get_value();
        let o = &cfg.options;
        let first = cfg.settings.first_day_of_week;
        (o.min_date.is_some_and(|min| unit.end(day, first) < min)
            || o.max_date.is_some_and(|max| unit.start(day, first) > max))
            || (unit == DateUnit::Day && o.exclude_date.is_some_and(|f| f.run(day)))
    }
    fn markers(self, d: CalendarDate, unit: DateUnit, props: &DayOptions) -> Markers {
        let mut marks = Markers {
            selected: props.selected,
            in_range: props.in_range,
            first: props.first_in_range,
            last: props.last_in_range,
            ..Default::default()
        };
        if self.selection.unit != unit {
            if matches!(unit, DateUnit::Month | DateUnit::Year)
                && matches!(
                    self.selection.unit,
                    DateUnit::Day | DateUnit::Week | DateUnit::Quarter
                )
            {
                marks.selected|=self.selection.value.with(|v|matches!(v,DateValue::Single(Some(value)) if unit.start(*value,0)==unit.start(d,0)));
            }
            return marks;
        }
        let first = self.config.with_value(|c| c.settings.first_day_of_week);
        let day = unit.start(d, first);
        let hovered = self.hover.get();
        marks.hovered = unit == DateUnit::Week && hovered == Some(day);
        self.selection.value.with(|v| {
            let norm = |x: &CalendarDate| unit.start(*x, first);
            marks.focus = v.first().is_some_and(|f| norm(f) == day);
            match v {
                DateValue::Single(_) => marks.selected |= marks.focus,
                DateValue::Multiple(v) => marks.selected |= v.iter().any(|d| norm(d) == day),
                DateValue::Range(Some(a), b) => {
                    let a = norm(a);
                    let b = b.as_ref().map(norm);
                    let end = b.or(hovered);
                    marks.selected |= a == day || b == Some(day);
                    marks.in_range |= end.is_some_and(|x| (a.min(x)..=a.max(x)).contains(&day));
                    marks.first |= day == a && end.is_none_or(|x| a <= x);
                    marks.last |= b == Some(day) || day == a && end.is_some_and(|x| x < a);
                }
                _ => {}
            }
        });
        marks
    }
    fn change_date(self, d: CalendarDate) {
        self.date.set(d);
        if let Some(f) = self.config.with_value(|c| c.options.on_date_change) {
            f.run(d);
        }
    }
    fn change_level(self, next: CalendarLevel, focus: CalendarDate) {
        let c = self.config.get_value();
        let level = next.clamp(c.options.min_level, c.options.max_level);
        self.level.set(level);
        if let Some(f) = c.options.on_level_change {
            f.run(level);
        }
        self.focus(self.unit(level).start(focus, c.settings.first_day_of_week));
    }
    fn focus(self, day: CalendarDate) {
        if self.config.with_value(|c| c.options.prevent_focus) {
            return;
        }
        self.cursor.set(Some(day));
        request_animation_frame(move || {
            let Some(Some(root)) = self.root.try_get_untracked() else {
                return;
            };
            let active = if self.selection.unit == DateUnit::Week
                && self.level.get_untracked() == CalendarLevel::Month
            {
                "[data-week-control]"
            } else {
                ""
            };
            let query =
                format!("{active}[data-date='{day}']:not(:disabled,[data-outside],[data-hidden])");
            if let Some(el) = root
                .query_selector(&query)
                .ok()
                .flatten()
                .or_else(|| {
                    root.query_selector("[data-date][tabindex='0']:not(:disabled)")
                        .ok()
                        .flatten()
                })
                .or_else(|| {
                    root.query_selector("[data-date]:not(:disabled,[data-hidden],[data-outside])")
                        .ok()
                        .flatten()
                })
            {
                dom::focus(&el);
            }
        });
    }
    fn page(self, level: CalendarLevel, forward: bool) {
        let cfg = self.config.get_value();
        let o = &cfg.options;
        let target = shift_month(
            self.date.get_untracked(),
            level_step(level)
                * o.columns_to_scroll.unwrap_or_else(|| cfg.columns()).max(1) as i32
                * if forward { 1 } else { -1 },
        );
        let start = level_start(level, target);
        if o.min_date
            .is_some_and(|min| shift_month(start, level_step(level) * cfg.columns() as i32) <= min)
            || o.max_date.is_some_and(|max| start > max)
        {
            return;
        }
        self.cursor.set(None);
        self.change_date(target);
        if let Some(f) = if forward { o.on_next } else { o.on_previous } {
            f.run(target);
        }
    }
    fn click(self, day: CalendarDate, unit: DateUnit, custom: Option<Callback<CalendarDate>>) {
        let c = self.config.get_value();
        let o = &c.options;
        if o.is_static {
            return;
        }
        if let Some(cb) = custom {
            cb.run(day);
        }
        if let Some(f) = match unit {
            DateUnit::Year => o.on_year_select,
            DateUnit::Month => o.on_month_select,
            DateUnit::Quarter => o.on_quarter_select,
            _ => o.on_day_click,
        } {
            f.run(day);
        }
        if self.selection.unit == unit {
            self.hover.set(None);
            if self.selection.selectable {
                self.selection.choose(day, c.settings.first_day_of_week);
            }
        } else if c.mode == ViewMode::Calendar {
            self.change_date(day);
            self.change_level(
                if unit == DateUnit::Year {
                    CalendarLevel::Year
                } else {
                    CalendarLevel::Month
                },
                day,
            );
        }
    }
    fn hover(self, day: CalendarDate, unit: DateUnit) {
        if let Some(f) = self.config.with_value(|c| c.options.on_hover) {
            f.run(day);
        }
        if self.selection.unit == unit
            && (unit == DateUnit::Week
                || self
                    .selection
                    .value
                    .with_untracked(|v| matches!(v, DateValue::Range(Some(_), None))))
        {
            let first = self.config.with_value(|c| c.settings.first_day_of_week);
            self.hover.set(Some(unit.start(day, first)));
        }
    }
    fn key(self, event: KeyboardEvent, day: CalendarDate, unit: DateUnit) {
        let cfg = self.config.get_value();
        let o = &cfg.options;
        if !o.enable_keyboard_navigation
            || o.is_static
            || event.default_prevented()
            || event.alt_key()
            || event.is_composing()
        {
            return;
        }
        let level = self.level.get_untracked().clamp(o.min_level, o.max_level);
        let first = cfg.settings.first_day_of_week;
        let key = event.key();
        let rtl = event
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .is_some_and(|el| dom::rtl(&el));
        let modified = event.ctrl_key() || event.meta_key();
        if !modified
            && matches!(
                key.as_str(),
                "ArrowRight" | "ArrowLeft" | "ArrowDown" | "ArrowUp"
            )
            && let Some(target) = event.target().and_then(|v| v.dyn_into::<Element>().ok())
            && let Some(root) = target
                .closest("[data-levels-group]")
                .ok()
                .flatten()
                .or_else(|| target.closest("table").ok().flatten())
        {
            let edge = handle_control_key_down(&event, &root);
            if edge.is_none() {
                if let Some(d) = document()
                    .active_element()
                    .and_then(|el| el.get_attribute("data-date"))
                    .and_then(|s| s.parse().ok())
                {
                    self.cursor.set(Some(d));
                    self.hover(d, unit);
                }
                event.stop_propagation();
                return;
            }
        }
        let width = match unit {
            DateUnit::Day => 7,
            DateUnit::Week => 1,
            DateUnit::Quarter => 4,
            _ => 3,
        };
        let delta: i32 = match key.as_str() {
            "ArrowLeft" => {
                if rtl {
                    1
                } else {
                    -1
                }
            }
            "ArrowRight" => {
                if rtl {
                    -1
                } else {
                    1
                }
            }
            "ArrowDown" => width,
            "ArrowUp" => -width,
            "PageUp" | "PageDown" | "Home" | "End" => 0,
            "y" | "Y" if level == CalendarLevel::Month => {
                event.prevent_default();
                self.change_level(CalendarLevel::Year, day);
                return;
            }
            _ => return,
        };
        event.prevent_default();
        event.stop_propagation();
        let shift = |d, n| match unit {
            DateUnit::Day => d + Duration::days(n as i64),
            DateUnit::Week => d + Duration::weeks(n as i64),
            DateUnit::Month => shift_month(d, n),
            DateUnit::Quarter => shift_month(d, n * 3),
            DateUnit::Year => shift_month(d, n * 12),
        };
        let mut next = match key.as_str() {
            "Home" if unit == DateUnit::Day => get_start_of_week(day, first),
            "End" if unit == DateUnit::Day => get_end_of_week(day, first),
            "Home" => level_start(level, day),
            "End" => shift(shift_month(level_start(level, day), level_step(level)), -1),
            "ArrowUp" | "ArrowDown" if modified => shift_month(
                day,
                delta.signum() * if event.shift_key() { 120 } else { 12 },
            ),
            "PageUp" | "PageDown" => shift_month(
                day,
                (if key == "PageUp" { -1 } else { 1 })
                    * if event.shift_key() {
                        12
                    } else {
                        level_step(level)
                    },
            ),
            _ => shift(day, delta),
        };
        let disabled = |d| {
            if unit == DateUnit::Week {
                (0..7).all(|i| self.disabled(d + Duration::days(i), DateUnit::Day))
            } else {
                self.disabled(d, unit) || self.custom(d, unit).disabled
            }
        };
        for _ in 0..366 {
            if !disabled(next) {
                break;
            }
            if delta == 0
                || o.min_date.is_some_and(|min| next < min && delta < 0)
                || o.max_date.is_some_and(|max| next > max && delta > 0)
            {
                return;
            }
            next = shift(next, delta);
        }
        if disabled(next) {
            return;
        }
        let from = level_start(level, self.date.get_untracked());
        let to = shift_month(from, cfg.columns() as i32 * level_step(level));
        if next < from || next >= to {
            if cfg.mode != ViewMode::Calendar {
                return;
            }
            self.change_date(if next >= to {
                shift_month(next, -((cfg.columns() - 1) as i32) * level_step(level))
            } else {
                next
            });
        }
        self.focus(next);
        self.hover(next, unit);
    }
    fn bind(
        self,
        view: AnyView,
        day: CalendarDate,
        unit: DateUnit,
        tab: Signal<bool>,
        aria: String,
        custom: Option<Callback<CalendarDate>>,
    ) -> AnyView {
        let cfg = self.config.get_value();
        let o = &cfg.options;
        let prevent = o.prevent_focus || o.is_static;
        let view = view.add_any_attr((
            attr::tabindex(move || if !prevent && tab.get() { 0 } else { -1 }),
            attr::aria_label(opt(aria)),
            custom_attribute("data-date", to_date_string(day)),
        ));
        if o.is_static {
            return view.into_any();
        }
        view.add_any_attr((
            on(ev::click, move |_| self.click(day, unit, custom)),
            on(ev::mouseenter, move |_| self.hover(day, unit)),
            on(ev::mousedown, move |e: web_sys::MouseEvent| {
                if prevent {
                    e.prevent_default();
                }
            }),
            on(ev::keydown, move |e| self.key(e, day, unit)),
        ))
        .into_any()
    }
    fn tab_order(
        self,
        controls: Vec<(CalendarDate, bool, bool)>,
        unit: DateUnit,
    ) -> Memo<Option<CalendarDate>> {
        let first = self.config.with_value(|c| c.settings.first_day_of_week);
        let now = unit.start(today(), first);
        Memo::new(move |_| {
            let cursor = self.cursor.get();
            let mut best = None;
            let mut score = 5;
            self.selection.value.with(|v| {
                for &(day, disabled, custom) in &controls {
                    if disabled {
                        continue;
                    }
                    let selected =
                        self.selection.unit == unit && v.contains(unit.start(day, first));
                    let rank = if cursor == Some(day) {
                        0
                    } else if selected || custom {
                        1
                    } else if now == day {
                        2
                    } else {
                        3
                    };
                    if rank < score {
                        score = rank;
                        best = Some(day);
                    }
                }
            });
            best
        })
    }
    fn month(self, month: CalendarDate) -> AnyView {
        use c::month as css;
        let c = self.config.get_value();
        let o = &c.options;
        let s = &c.settings;
        let unit = self.unit(CalendarLevel::Month);
        let weeks = get_month_days(month, s.first_day_of_week, s.consistent_weeks);
        let hidden =
            |d| o.hide_outside_dates.unwrap_or(c.columns() > 1) && !is_same_month(d, month);
        let week_controls = unit == DateUnit::Week;
        let numbers = o.with_week_numbers || week_controls;
        let props = weeks
            .iter()
            .flatten()
            .map(|&d| self.custom(d, DateUnit::Day))
            .collect::<Vec<_>>();
        let order = if week_controls {
            weeks
                .iter()
                .map(|week| {
                    (
                        week[0],
                        week.iter().all(|&d| self.disabled(d, DateUnit::Day)),
                        false,
                    )
                })
                .collect()
        } else {
            weeks
                .iter()
                .flatten()
                .zip(&props)
                .map(|(&d, p)| {
                    (
                        d,
                        p.disabled || self.disabled(d, DateUnit::Day) || hidden(d),
                        p.selected,
                    )
                })
                .collect()
        };
        let tab = self.tab_order(order, unit);
        let mut number_vars = String::new();
        set(&mut number_vars, "--wn-fz", &font_size(&c.size));
        set(&mut number_vars, "--wn-size", &size_var("wn-size", &c.size));
        let rows=weeks.iter().enumerate().map(|(i,week)|{
            let start=week[0];
            let week_number=numbers.then(||{
                let n=week_number(week);
                let number=if week_controls{
                    let disabled=week.iter().all(|d|self.disabled(*d,DateUnit::Day));
                    let aria=format!("{} {} {}",format_date(start,"D MMMM YYYY",&s.locale),s.label_separator,format_date(week[6],"D MMMM YYYY",&s.locale));
                    let button=view!{<button type="button" class=control_class(&c.styles,"weekControl",&named(css::WEEK_CONTROL,c.selector,"weekControl"))
                        data-week-control="true" disabled=disabled data-disabled=flag(disabled)
                        data-selected=move||flag(self.markers(start,DateUnit::Week,&DayOptions::default()).selected)>{n}</button>};
                    self.bind(button.into_any(),start,unit,Signal::derive(move||tab.get()==Some(start)),aria,None)
                }else{n.into_any()};
                view!{<td class=c.class("weekNumber",css::WEEK_NUMBER) style=c.styles.css("weekNumber",&number_vars)>{number}</td>}
            });
            let days=week.iter().enumerate().map(|(j,&d)|{
                let props=props[i*7+j].clone();
                let aria=opt(props.aria_label.clone()).or_else(||o.get_day_aria_label.map(|f|f.run(d))).unwrap_or_else(||format_date(d,"D MMMM YYYY",&s.locale));
                let extra_class=if week_controls{join(&[&props.class,c::week_picker::WEEK_DAY])}else{props.class.clone()};
                let disabled=self.disabled(d,DateUnit::Day)||props.disabled;
                let style=props.style.clone();
                let click=props.on_click;
                let state=Memo::new(move|_|self.markers(d,unit,&props));
                let cell=DayCell{size:c.size.clone(),full:o.full_width,hidden:hidden(d),outside:!is_same_month(d,month),
                    weekend:s.weekend_days.contains(&day_of_week(d)),highlight_today:o.highlight_today,disabled:disabled.into(),
                    is_static:o.is_static,markers:state.into(),styles:c.styles.clone(),selector:c.selector,extra_class,extra_style:style}
                    .render(d,o.render_day.map(|f|f.run(d)));
                let button=self.bind(cell,d,unit,Signal::derive(move||!week_controls&&tab.get()==Some(d)),aria,click);
                view!{<td class=c.class("monthCell",css::MONTH_CELL) style=c.css("monthCell") data-with-spacing=flag(o.with_cell_spacing)>{button}</td>}
            }).collect_view();
            let row=c.class("monthRow",if week_controls{c::week_picker::WEEK_ROW}else{""});
            view!{<tr class=row style=c.css("monthRow")>{week_number}{days}</tr>}
        }).collect_view();
        view!{<table class=c.class("month",css::MONTH) style=c.css("month") data-size=opt(c.size.clone()) data-full-width=flag(o.full_width)>
            {(!o.hide_weekdays).then(||view!{<thead class=c.class("monthThead","")>
                <WeekdaysRow first_day_of_week=s.first_day_of_week weekday_format=o.weekday_format.clone()
                    locale=s.locale.clone() size=c.size.clone() with_week_numbers=numbers selector=c.selector
                    styles=c.styles.clone() formatter=o.weekday_formatter/>
            </thead>})}
            <tbody class=c.class("monthTbody","")>{rows}</tbody>
        </table>}.into_any()
    }
    fn list(self, level: CalendarLevel, day: CalendarDate) -> AnyView {
        let c = self.config.get_value();
        let o = &c.options;
        let unit = self.unit(level);
        let (start, count, cols, step, format, prefix, table, cell, extra) = match unit {
            DateUnit::Year => (
                decade(day),
                10,
                3,
                12,
                &o.years_list_format,
                "yearsList",
                c::years_list::YEARS_LIST,
                c::years_list::YEARS_LIST_CELL,
                "",
            ),
            DateUnit::Quarter => (
                year_start(day),
                4,
                4,
                3,
                &o.quarters_list_format,
                "quartersList",
                c::quarters_list::QUARTERS_LIST,
                c::quarters_list::QUARTERS_LIST_CELL,
                c::quarters_list::QUARTERS_LIST_CONTROL,
            ),
            DateUnit::Month => (
                year_start(day),
                12,
                3,
                1,
                &o.months_list_format,
                "monthsList",
                c::months_list::MONTHS_LIST,
                c::months_list::MONTHS_LIST_CELL,
                "",
            ),
            _ => return self.month(day),
        };
        let controls = (0..count)
            .map(|i| {
                let d = shift_month(start, i * step);
                let p = self.custom(d, unit);
                (d, p.disabled || self.disabled(d, unit), p)
            })
            .collect::<Vec<_>>();
        let tab = self.tab_order(
            controls
                .iter()
                .map(|(d, b, p)| (*d, *b, p.selected))
                .collect(),
            unit,
        );
        let rows=controls.chunks(cols).map(|row|{
            let cells=row.iter().map(|(d,b,p)|{
                let d=*d;
                let label=format_date(d,format,&c.settings.locale);
                let props=p.clone();let markers=Memo::new(move|_|self.markers(d,unit,&props));
                let class=join(&[&c.class(&format!("{prefix}Control"),extra),&p.class]);
                let styles=if p.style.is_empty(){c.styles.clone()}else{c.styles.clone().style("pickerControl",&p.style)};
                let button=picker_control(c.size.clone(),o.full_width,(*b).into(),markers.into(),styles,c.selector,class,label.into_any());
                let button=self.bind(button,d,unit,Signal::derive(move||tab.get()==Some(d)),p.aria_label.clone(),p.on_click);
                view!{<td class=c.class(&format!("{prefix}Cell"),cell) data-with-spacing=flag(o.with_cell_spacing)>{button}</td>}
            }).collect_view();
            view!{<tr class=c.class(&format!("{prefix}Row"),"")>{cells}</tr>}
        }).collect_view();
        view!{<table class=c.class(prefix,table) data-size=opt(c.size.clone()) data-full-width=flag(o.full_width) style=c.css(prefix)><tbody>{rows}</tbody></table>}.into_any()
    }
}

impl CalendarModel {
    fn panel(self, level: CalendarLevel, day: CalendarDate, index: usize) -> AnyView {
        let c = self.config.get_value();
        let o = &c.options;
        let s = &c.settings;
        let list = self.list(level, day);
        if c.mode == ViewMode::List {
            return list;
        }
        let start = level_start(level, day);
        let end = shift_month(start, level_step(level));
        let label = match level {
            CalendarLevel::Month => format_date(day, &o.month_label_format, &s.locale),
            CalendarLevel::Year => format_date(day, &o.year_label_format, &s.locale),
            CalendarLevel::Decade => format!(
                "{} {} {}",
                format_date(start, &o.decade_label_format, &s.locale),
                s.label_separator,
                format_date(end - Duration::days(1), &o.decade_label_format, &s.locale)
            ),
        };
        let native = o.with_native_level_select.then(|| NativeLevelSelect {
            date: day,
            level,
            min_date: o.min_date,
            max_date: o.max_date,
            years_range: o.years_select_range,
            locale: s.locale.clone(),
            on_change: Callback::new(move |d| {
                self.change_date(shift_month(d, -(index as i32) * level_step(level)))
            }),
            disabled: false,
        });
        let previous_disabled = o
            .previous_disabled
            .unwrap_or_else(|| o.min_date.is_some_and(|d| d >= start));
        let next_disabled = o
            .next_disabled
            .unwrap_or_else(|| o.max_date.is_some_and(|d| d < end));
        let on_level_click = o.on_level_click;
        let mode = c.mode;
        let name = match self.unit(level) {
            DateUnit::Year => "decadeLevel",
            DateUnit::Month => "yearLevel",
            DateUnit::Quarter => "quarterLevel",
            _ => "monthLevel",
        };
        view!{
            <div class=c.class(name,"") style=c.css(name) data-size=opt(c.size.clone())
                data-month-level=flag(name=="monthLevel") data-year-level=flag(name=="yearLevel")
                data-quarter-level=flag(name=="quarterLevel") data-decade-level=flag(name=="decadeLevel")>
                <CalendarHeader label size=c.size.clone() selector=c.selector styles=c.styles.clone()
                    full_width=o.full_width prevent_focus=o.prevent_focus
                    previous_label=o.previous_label.clone() next_label=o.next_label.clone() level_control_aria_label=o.level_control_aria_label.clone()
                    next_icon=o.next_icon.clone() previous_icon=o.previous_icon.clone() header_controls_order=o.header_controls_order
                    with_previous=o.with_previous&&index==0 with_next=o.with_next&&index+1==c.columns()
                    previous_disabled next_disabled native has_next_level=o.has_next_level.unwrap_or(level<o.max_level)
                    on_previous=Callback::new(move|_|self.page(level,false))
                    on_next=Callback::new(move|_|self.page(level,true))
                    on_level_click=Callback::new(move|_|{
                        if let Some(f)=on_level_click{f.run(());}
                        if mode==ViewMode::Calendar{
                            self.change_level(if level==CalendarLevel::Month{CalendarLevel::Year}else{CalendarLevel::Decade},day);
                        }
                    })/>
                {list}
            </div>
        }.into_any()
    }
    pub fn render(self, presets: Vec<DatePreset>) -> AnyView {
        let c = self.config.get_value();
        let o = &c.options;
        let panels = move |(level, day): (CalendarLevel, CalendarDate)| {
            let c = self.config.get_value();
            if matches!(c.mode, ViewMode::List | ViewMode::Level) {
                return self.panel(level, day, 0);
            }
            let children = (0..c.columns())
                .map(|i| self.panel(level, shift_month(day, level_step(level) * i as i32), i))
                .collect_view();
            view!{<LevelsGroup selector=c.selector styles=c.styles.clone() size=c.size.clone() full_width=c.options.full_width>{children}</LevelsGroup>}.into_any()
        };
        // Keep each grid's date-specific event handlers and its signals in the same owner.
        let panels = view! {<For each=move||[(self.active_level(),self.date.get())] key=|(level,day)|(*level as u8,*day) children=panels/>};
        if c.mode != ViewMode::Calendar {
            return panels.into_any();
        }
        let quarter = self.selection.unit == DateUnit::Quarter;
        let calendar = view! {<div node_ref=self.root class=c.class(if quarter{"quarterPicker"}else{"calendar"},"") style=c.css("calendar")
        data-calendar=flag(!quarter) data-quarter-picker=flag(quarter) data-size=opt(c.size.clone()) data-full-width=flag(o.full_width)
        on:mouseleave=move|_|self.hover.set(None)>{panels}</div>};
        if presets.is_empty() {
            return calendar.into_any();
        }
        let (root, list, button, part) = match self.selection.unit {
            DateUnit::Day => (
                c::date_picker::DATE_PICKER_ROOT,
                c::date_picker::PRESETS_LIST,
                c::date_picker::PRESET_BUTTON,
                "datePickerRoot",
            ),
            DateUnit::Week => (
                c::week_picker::WEEK_PICKER_ROOT,
                c::week_picker::PRESETS_LIST,
                c::week_picker::PRESET_BUTTON,
                "weekPickerRoot",
            ),
            DateUnit::Month => (
                c::month_picker::MONTH_PICKER_ROOT,
                c::month_picker::PRESETS_LIST,
                c::month_picker::PRESET_BUTTON,
                "monthPickerRoot",
            ),
            DateUnit::Quarter => (
                c::quarter_picker::QUARTER_PICKER_ROOT,
                c::quarter_picker::PRESETS_LIST,
                c::quarter_picker::PRESET_BUTTON,
                "quarterPickerRoot",
            ),
            DateUnit::Year => (
                c::year_picker::YEAR_PICKER_ROOT,
                c::year_picker::PRESETS_LIST,
                c::year_picker::PRESET_BUTTON,
                "yearPickerRoot",
            ),
        };
        let mut vars = String::new();
        set(&mut vars, "--preset-font-size", &font_size(&c.size));
        let preset_select = o.on_preset_select;
        let buttons=presets.into_iter().enumerate().map(|(index,preset)|{
            let unit=self.selection.unit;let first=c.settings.first_day_of_week;
            let value=preset.value.map(|d|unit.start(*d,first));let prevent=o.prevent_focus;
            view!{<button type="button" class=control_class(&c.styles,"presetButton",&named(button,c.selector,"presetButton"))
                tabindex=if prevent{-1}else{0} data-preset="true" on:mousedown=move|e|if prevent{e.prevent_default();}
                on:keydown=move|e|dom::navigate(&e,"[data-presets]","[data-preset]",true,true,false)
                on:click=move|_|{
                    if let Some(d)=value.first(){self.change_date(*d);}
                    self.level.set(minimum_level(unit));self.hover.set(None);
                    if let Some(f)=preset_select{f.run(index);}else{self.selection.set(value.clone());}
                }>{preset.label}</button>}
        }).collect_view();
        view!{<div class=c.class(part,root) style=c.styles.css(part,&vars) data-size=opt(c.size.clone()) data-full-width=flag(o.full_width)>
            <div class=c.class("presetsList",list) data-presets="true">{buttons}</div>{calendar}
        </div>}.into_any()
    }
}

macro_rules! calendar_component {
    ($name:ident,$unit:ident,$mode:ident,$at:ident,$default:literal) => {
        #[component]
        pub fn $name(
            #[prop(optional)] $at: Option<RwSignal<CalendarDate>>,
            #[prop(optional)] default_date: Option<CalendarDate>,
            #[prop(optional)] level: Option<RwSignal<CalendarLevel>>,
            #[prop(optional, into)] default_level: Option<CalendarLevel>,
            #[prop(optional, into)] min_level: Option<CalendarLevel>,
            #[prop(optional, into)] max_level: Option<CalendarLevel>,
            #[prop(optional, into)] kind: DatePickerType,
            #[prop(optional)] value: Option<RwSignal<DateValue>>,
            #[prop(optional, into)] default_value: Option<DateValue>,
            #[prop(optional)] on_change: Option<Callback<DateValue>>,
            #[prop(optional)] on_date_change: Option<Callback<CalendarDate>>,
            #[prop(optional)] on_level_change: Option<Callback<CalendarLevel>>,
            #[prop(optional)] on_day_click: Option<Callback<CalendarDate>>,
            #[prop(optional)] on_month_select: Option<Callback<CalendarDate>>,
            #[prop(optional)] on_year_select: Option<Callback<CalendarDate>>,
            #[prop(optional)] on_quarter_select: Option<Callback<CalendarDate>>,
            #[prop(optional)] allow_deselect: bool,
            #[prop(optional)] allow_single_date_in_range: bool,
            #[prop(optional)] min_date: Option<CalendarDate>,
            #[prop(optional)] max_date: Option<CalendarDate>,
            #[prop(optional)] number_of_columns: Option<usize>,
            #[prop(optional)] columns_to_scroll: Option<usize>,
            #[prop(optional)] full_width: Option<bool>,
            #[prop(optional)] hide_weekdays: Option<bool>,
            #[prop(optional)] hide_outside_dates: Option<bool>,
            #[prop(optional)] highlight_today: Option<bool>,
            #[prop(optional)] with_week_numbers: Option<bool>,
            #[prop(optional)] with_cell_spacing: Option<bool>,
            #[prop(optional)] with_native_level_select: Option<bool>,
            #[prop(optional)] years_select_range: Option<[i32; 2]>,
            #[prop(optional)] is_static: Option<bool>,
            #[prop(optional)] first_day_of_week: Option<u32>,
            #[prop(optional)] weekend_days: Option<Vec<u32>>,
            #[prop(optional, into)] locale: Option<String>,
            #[prop(optional)] consistent_weeks: Option<bool>,
            #[prop(optional)] render_day: Option<Callback<CalendarDate, AnyView>>,
            #[prop(optional)] get_day_props: Option<Callback<CalendarDate, DayOptions>>,
            #[prop(optional)] exclude_date: Option<Callback<CalendarDate, bool>>,
            #[prop(optional)] presets: Vec<DatePreset>,
            #[prop(default=$default.into(),into)] size: String,
            #[prop(optional)] options: CalendarOptions,
            #[prop(optional)] styles: Styles,
        ) -> impl IntoView {
            let mut options = options;
            macro_rules! set_value {
                ($field:ident) => {
                    if let Some(v) = $field {
                        options.$field = v;
                    }
                };
            }
            macro_rules! set_opt {
                ($field:ident) => {
                    if $field.is_some() {
                        options.$field = $field;
                    }
                };
            }
            set_value!(min_level);
            set_value!(max_level);
            set_value!(hide_weekdays);
            set_value!(full_width);
            set_value!(with_cell_spacing);
            set_value!(highlight_today);
            set_value!(with_week_numbers);
            set_value!(is_static);
            set_value!(number_of_columns);
            set_value!(with_native_level_select);
            set_value!(locale);
            set_opt!(hide_outside_dates);
            set_opt!(first_day_of_week);
            set_opt!(weekend_days);
            set_opt!(consistent_weeks);
            set_opt!(on_date_change);
            set_opt!(on_level_change);
            set_opt!(on_day_click);
            set_opt!(on_month_select);
            set_opt!(on_year_select);
            set_opt!(on_quarter_select);
            set_opt!(render_day);
            set_opt!(get_day_props);
            set_opt!(exclude_date);
            set_opt!(years_select_range);
            set_opt!(columns_to_scroll);
            set_opt!(min_date);
            set_opt!(max_date);
            let unit = DateUnit::$unit;
            let level = level.unwrap_or_else(|| {
                RwSignal::new(default_level.unwrap_or_else(|| minimum_level(unit)))
            });
            let at = $at.unwrap_or_else(|| {
                RwSignal::new(default_date.unwrap_or_else(|| {
                    get_default_clamped_date(options.min_date, options.max_date)
                }))
            });
            let mut selection = Selection::new(value, default_value, kind, unit);
            selection.selectable = matches!(
                stringify!($name),
                "DatePicker" | "MonthPicker" | "QuarterPicker" | "YearPicker" | "WeekPicker"
            ) || value.is_some()
                || on_change.is_some();
            selection.allow_deselect = allow_deselect;
            selection.allow_single = allow_single_date_in_range;
            selection.on_change = on_change;
            CalendarModel::new(
                options,
                size,
                styles,
                stringify!($name),
                ViewMode::$mode,
                at,
                level,
                selection,
            )
            .render(presets)
        }
    };
}
calendar_component!(Calendar, Day, Calendar, date, "");
calendar_component!(DatePicker, Day, Calendar, date, "sm");
calendar_component!(WeekPicker, Week, Calendar, date, "sm");
calendar_component!(MonthPicker, Month, Calendar, date, "");
calendar_component!(QuarterPicker, Quarter, Calendar, date, "");
calendar_component!(YearPicker, Year, Calendar, date, "");
calendar_component!(Month, Day, List, month, "");
calendar_component!(YearsList, Year, List, decade, "");
calendar_component!(MonthsList, Month, List, year, "");
calendar_component!(QuartersList, Quarter, List, year, "");
calendar_component!(DecadeLevel, Year, Level, decade, "");
calendar_component!(YearLevel, Month, Level, year, "");
calendar_component!(QuarterLevel, Quarter, Level, year, "");
calendar_component!(MonthLevel, Day, Level, month, "");
calendar_component!(DecadeLevelGroup, Year, Group, decade, "");
calendar_component!(YearLevelGroup, Month, Group, year, "");
calendar_component!(QuarterLevelGroup, Quarter, Group, year, "");
calendar_component!(MonthLevelGroup, Day, Group, month, "");
