use chrono::{Datelike, Duration, Months, Timelike};
pub use chrono::{
    NaiveDate as CalendarDate, NaiveDateTime as CalendarDateTime, NaiveTime as ClockTime,
};
use leptos::{context::Provider, prelude::*};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatesSettings {
    pub locale: String,
    pub first_day_of_week: u32,
    pub weekend_days: Vec<u32>,
    pub label_separator: String,
    pub consistent_weeks: bool,
}
pub static DATES_PROVIDER_DEFAULT_SETTINGS: std::sync::LazyLock<DatesSettings> =
    std::sync::LazyLock::new(DatesSettings::default);
impl Default for DatesSettings {
    fn default() -> Self {
        Self {
            locale: "en".into(),
            first_day_of_week: 1,
            weekend_days: vec![0, 6],
            label_separator: "–".into(),
            consistent_weeks: false,
        }
    }
}
#[component]
pub fn DatesProvider(
    #[prop(optional)] settings: DatesSettings,
    children: Children,
) -> impl IntoView {
    view! {<Provider value=Arc::new(settings)>{children()}</Provider>}
}
pub fn use_dates_context() -> Arc<DatesSettings> {
    use_context().unwrap_or_default()
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum DatePickerType {
    #[default]
    Single,
    Multiple,
    Range,
}
impl From<&str> for DatePickerType {
    fn from(v: &str) -> Self {
        match v {
            "multiple" => Self::Multiple,
            "range" => Self::Range,
            _ => Self::Single,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DatesValue<T = CalendarDate> {
    Single(Option<T>),
    Multiple(Vec<T>),
    Range(Option<T>, Option<T>),
}
pub type DateValue = DatesValue<CalendarDate>;
pub type DateTimeValue = DatesValue<CalendarDateTime>;
impl<T> Default for DatesValue<T> {
    fn default() -> Self {
        Self::Single(None)
    }
}
impl<T> From<T> for DatesValue<T> {
    fn from(date: T) -> Self {
        Self::Single(Some(date))
    }
}
impl<T> From<Vec<T>> for DatesValue<T> {
    fn from(value: Vec<T>) -> Self {
        Self::Multiple(value)
    }
}
impl<T> From<[T; 2]> for DatesValue<T> {
    fn from([a, b]: [T; 2]) -> Self {
        Self::Range(Some(a), Some(b))
    }
}
impl<T> DatesValue<T> {
    pub fn empty(kind: DatePickerType) -> Self {
        match kind {
            DatePickerType::Single => Self::Single(None),
            DatePickerType::Multiple => Self::Multiple(Vec::new()),
            DatePickerType::Range => Self::Range(None, None),
        }
    }
    pub fn kind(&self) -> DatePickerType {
        match self {
            Self::Single(_) => DatePickerType::Single,
            Self::Multiple(_) => DatePickerType::Multiple,
            Self::Range(..) => DatePickerType::Range,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.first().is_none()
    }
    pub fn complete(&self) -> bool {
        match self {
            Self::Range(a, b) => a.is_some() && b.is_some(),
            _ => !self.is_empty(),
        }
    }
    pub fn first(&self) -> Option<&T> {
        match self {
            Self::Range(a, _) | Self::Single(a) => a.as_ref(),
            Self::Multiple(v) => v.first(),
        }
    }
    pub fn map<U>(&self, mut f: impl FnMut(&T) -> U) -> DatesValue<U> {
        match self {
            Self::Single(v) => DatesValue::Single(v.as_ref().map(f)),
            Self::Multiple(v) => DatesValue::Multiple(v.iter().map(f).collect()),
            Self::Range(a, b) => DatesValue::Range(a.as_ref().map(&mut f), b.as_ref().map(f)),
        }
    }
    pub fn format(&self, sep: &str, mut f: impl FnMut(&T) -> String) -> String {
        match self {
            Self::Single(v) => v.as_ref().map(f).unwrap_or_default(),
            Self::Multiple(v) => v.iter().map(f).collect::<Vec<_>>().join(", "),
            Self::Range(Some(a), b) => {
                format!("{} {sep} {}", f(a), b.as_ref().map(f).unwrap_or_default())
            }
            _ => String::new(),
        }
    }
}
impl<T: Copy + Ord> DatesValue<T> {
    pub fn select(&mut self, date: T, allow_deselect: bool, allow_single_date_in_range: bool) {
        match self {
            Self::Single(v) => *v = (!allow_deselect || *v != Some(date)).then_some(date),
            Self::Multiple(v) => {
                if let Some(i) = v.iter().position(|x| *x == date) {
                    v.remove(i);
                } else {
                    v.push(date);
                }
            }
            Self::Range(Some(a), None) => {
                *self = if *a == date && !allow_single_date_in_range {
                    Self::Range(None, None)
                } else {
                    Self::Range(Some((*a).min(date)), Some((*a).max(date)))
                }
            }
            Self::Range(a, b) => {
                *a = Some(date);
                *b = None;
            }
        }
    }
    pub fn contains(&self, date: T) -> bool {
        match self {
            Self::Single(v) => *v == Some(date),
            Self::Multiple(v) => v.contains(&date),
            Self::Range(a, b) => *a == Some(date) || *b == Some(date),
        }
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CalendarLevel {
    #[default]
    Month,
    Year,
    Decade,
}
impl From<&str> for CalendarLevel {
    fn from(v: &str) -> Self {
        match v {
            "decade" => Self::Decade,
            "year" => Self::Year,
            _ => Self::Month,
        }
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum DateUnit {
    #[default]
    Day,
    Week,
    Month,
    Quarter,
    Year,
}
impl DateUnit {
    pub fn start(self, d: CalendarDate, first: u32) -> CalendarDate {
        match self {
            Self::Day => d,
            Self::Week => get_start_of_week(d, first),
            Self::Month => month_start(d),
            Self::Quarter => get_quarter_start(d),
            Self::Year => year_start(d),
        }
    }
    pub fn end(self, d: CalendarDate, first: u32) -> CalendarDate {
        let start = self.start(d, first);
        match self {
            Self::Day => start,
            Self::Week => start + Duration::days(6),
            _ => {
                shift_month(
                    start,
                    match self {
                        Self::Month => 1,
                        Self::Quarter => 3,
                        _ => 12,
                    },
                ) - Duration::days(1)
            }
        }
    }
}

pub fn date(year: i32, month: u32, day: u32) -> CalendarDate {
    CalendarDate::from_ymd_opt(year, month, day).expect("invalid calendar date")
}
pub fn today() -> CalendarDate {
    local_now().date()
}
#[cfg(target_arch = "wasm32")]
pub fn local_now() -> CalendarDateTime {
    let now = js_sys::Date::new_0();
    date(
        now.get_full_year() as i32,
        now.get_month() + 1,
        now.get_date(),
    )
    .and_hms_opt(now.get_hours(), now.get_minutes(), now.get_seconds())
    .unwrap()
}
#[cfg(not(target_arch = "wasm32"))]
pub fn local_now() -> CalendarDateTime {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    chrono::DateTime::from_timestamp(now.as_secs() as i64, 0)
        .unwrap()
        .naive_utc()
}
pub fn to_date_string(d: CalendarDate) -> String {
    d.format("%Y-%m-%d").to_string()
}
pub fn to_date_time_string(d: CalendarDateTime) -> String {
    d.format("%Y-%m-%d %H:%M:%S").to_string()
}
pub fn assign_time(d: CalendarDate, t: ClockTime) -> CalendarDateTime {
    d.and_time(t)
}
pub fn clamp_date<T: Ord>(min: Option<T>, max: Option<T>, mut date: T) -> T {
    if let Some(m) = min {
        date = date.max(m);
    }
    if let Some(m) = max {
        date = date.min(m);
    }
    date
}
pub fn get_default_clamped_date(
    min: Option<CalendarDate>,
    max: Option<CalendarDate>,
) -> CalendarDate {
    clamp_date(min, max, today())
}
pub fn day_of_week(d: CalendarDate) -> u32 {
    d.weekday().num_days_from_sunday()
}
pub fn month_start(d: CalendarDate) -> CalendarDate {
    d.with_day(1).unwrap()
}
pub fn year_start(d: CalendarDate) -> CalendarDate {
    d.with_ordinal(1).unwrap()
}
pub fn get_quarter_start(d: CalendarDate) -> CalendarDate {
    date(d.year(), d.month0() / 3 * 3 + 1, 1)
}
pub fn get_start_of_week(d: CalendarDate, first_day_of_week: u32) -> CalendarDate {
    d - Duration::days(((day_of_week(d) + 7 - (first_day_of_week % 7)) % 7) as i64)
}
pub fn get_end_of_week(d: CalendarDate, first_day_of_week: u32) -> CalendarDate {
    get_start_of_week(d, first_day_of_week) + Duration::days(6)
}
pub fn is_same_month(a: CalendarDate, b: CalendarDate) -> bool {
    (a.year(), a.month()) == (b.year(), b.month())
}
pub fn shift_month(d: CalendarDate, months: i32) -> CalendarDate {
    let by = Months::new(months.unsigned_abs());
    if months >= 0 {
        d.checked_add_months(by)
    } else {
        d.checked_sub_months(by)
    }
    .unwrap_or(d)
}
pub fn get_month_days(
    month: CalendarDate,
    first_day_of_week: u32,
    consistent_weeks: bool,
) -> Vec<[CalendarDate; 7]> {
    let first = month_start(month);
    let start = get_start_of_week(first, first_day_of_week);
    let total = if consistent_weeks {
        6
    } else {
        ((shift_month(first, 1) - start).num_days() + 6) / 7
    };
    (0..total)
        .map(|week| std::array::from_fn(|day| start + Duration::days(week * 7 + day as i64)))
        .collect()
}
pub fn week_number(week: &[CalendarDate; 7]) -> u32 {
    week.iter()
        .find(|d| day_of_week(**d) == 1)
        .unwrap()
        .iso_week()
        .week()
}
pub fn parse_time(text: &str) -> Option<ClockTime> {
    let mut parts = text.trim().split(':');
    let h = parts.next()?.parse().ok()?;
    let m = parts.next()?.parse().ok()?;
    let s = parts.next().unwrap_or("0").parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    ClockTime::from_hms_opt(h, m, s)
}
pub fn is_time_after(value: &str, compare_to: &str) -> bool {
    parse_time(value)
        .zip(parse_time(compare_to))
        .is_some_and(|(a, b)| a > b)
}
pub fn is_time_before(value: &str, compare_to: &str) -> bool {
    parse_time(value)
        .zip(parse_time(compare_to))
        .is_some_and(|(a, b)| a < b)
}
pub fn get_time_range(start: &str, end: &str, interval: &str) -> Vec<String> {
    let (Some(a), Some(b), Some(step)) = (parse_time(start), parse_time(end), parse_time(interval))
    else {
        return Vec::new();
    };
    let step = step.num_seconds_from_midnight();
    if step == 0 {
        return Vec::new();
    }
    (a.num_seconds_from_midnight()..=b.num_seconds_from_midnight())
        .step_by(step as usize)
        .map(|s| {
            ClockTime::from_num_seconds_from_midnight_opt(s, 0)
                .unwrap()
                .format("%H:%M:%S")
                .to_string()
        })
        .collect()
}
pub fn format_time(t: ClockTime, twelve: bool, seconds: bool, am: &str, pm: &str) -> String {
    let hours = if twelve {
        t.hour12().1.to_string()
    } else {
        format!("{:02}", t.hour())
    };
    let mut result = format!("{hours}:{:02}", t.minute());
    if seconds {
        result.push_str(&format!(":{:02}", t.second()));
    }
    if twelve {
        result.push(' ');
        result.push_str(if t.hour() >= 12 { pm } else { am });
    }
    result
}

fn localized(d: CalendarDate, locale: &str, month: bool, short: bool) -> String {
    #[cfg(target_arch = "wasm32")]
    if !locale.is_empty() && locale != "en" {
        let opts = js_sys::Object::new();
        let key = if month { "month" } else { "weekday" };
        let format = if short { "short" } else { "long" };
        let _ = js_sys::Reflect::set(&opts, &key.into(), &format.into());
        return js_sys::Date::new_with_year_month_day(
            d.year() as u32,
            d.month0() as i32,
            d.day() as i32,
        )
        .to_locale_date_string(locale, &opts)
        .into();
    }
    let _ = locale;
    d.format(match (month, short) {
        (true, true) => "%b",
        (true, false) => "%B",
        (false, true) => "%a",
        _ => "%A",
    })
    .to_string()
}

fn tokens(mut pattern: &str, mut visit: impl FnMut(&str, bool)) {
    const TOKENS: &[&str] = &[
        "YYYY", "MMMM", "dddd", "MMM", "ddd", "SSS", "YY", "MM", "DD", "Do", "dd", "HH", "hh",
        "mm", "ss", "WW", "M", "D", "Q", "d", "H", "h", "m", "s", "A", "a", "W",
    ];
    while !pattern.is_empty() {
        if pattern.starts_with('[')
            && let Some(stop) = pattern.find(']')
        {
            visit(&pattern[1..stop], true);
            pattern = &pattern[stop + 1..];
            continue;
        }
        if let Some(t) = TOKENS.iter().find(|s| pattern.starts_with(**s)) {
            visit(t, false);
            pattern = &pattern[t.len()..];
        } else {
            let n = pattern.chars().next().unwrap().len_utf8();
            visit(&pattern[..n], true);
            pattern = &pattern[n..];
        }
    }
}
pub fn format_date(d: CalendarDate, pattern: &str, locale: &str) -> String {
    format_date_time(d.and_time(ClockTime::MIN), pattern, locale)
}
pub fn format_date_time(value: CalendarDateTime, pattern: &str, locale: &str) -> String {
    let d = value.date();
    let t = value.time();
    let mut out = String::new();
    tokens(pattern, |token, literal| {
        if literal {
            out.push_str(token);
            return;
        }
        let text = match token {
            "YYYY" => format!("{:04}", d.year()),
            "YY" => format!("{:02}", d.year().rem_euclid(100)),
            "MMMM" | "MMM" => localized(d, locale, true, token == "MMM"),
            "M" => d.month().to_string(),
            "MM" => format!("{:02}", d.month()),
            "Q" => (d.month0() / 3 + 1).to_string(),
            "DD" => format!("{:02}", d.day()),
            "D" => d.day().to_string(),
            "Do" => format!(
                "{}{}",
                d.day(),
                match d.day() {
                    1 | 21 | 31 => "st",
                    2 | 22 => "nd",
                    3 | 23 => "rd",
                    _ => "th",
                }
            ),
            "dddd" | "ddd" => localized(d, locale, false, token == "ddd"),
            "dd" => localized(d, locale, false, true).chars().take(2).collect(),
            "d" => day_of_week(d).to_string(),
            "W" => d.iso_week().week().to_string(),
            "WW" => format!("{:02}", d.iso_week().week()),
            "HH" => format!("{:02}", t.hour()),
            "H" => t.hour().to_string(),
            "hh" => format!("{:02}", t.hour12().1),
            "h" => t.hour12().1.to_string(),
            "mm" => format!("{:02}", t.minute()),
            "m" => t.minute().to_string(),
            "ss" => format!("{:02}", t.second()),
            "s" => t.second().to_string(),
            "SSS" => format!("{:03}", t.nanosecond() / 1_000_000),
            "A" => {
                if t.hour() >= 12 {
                    "PM".into()
                } else {
                    "AM".into()
                }
            }
            "a" => {
                if t.hour() >= 12 {
                    "pm".into()
                } else {
                    "am".into()
                }
            }
            _ => token.into(),
        };
        out.push_str(&text);
    });
    out
}
pub fn parse_date(value: &str, pattern: &str, locale: &str) -> Option<CalendarDate> {
    parse_date_time(value, pattern, locale).map(|v| v.date())
}
pub fn parse_date_time(value: &str, pattern: &str, locale: &str) -> Option<CalendarDateTime> {
    let text = value.trim();
    if let Some((day, time)) = text.split_once([' ', 'T'])
        && let Ok(day) = CalendarDate::parse_from_str(day, "%Y-%m-%d")
        && let Some(time) = parse_time(time)
    {
        return Some(day.and_time(time));
    }
    if let Ok(d) = CalendarDate::parse_from_str(text, "%Y-%m-%d") {
        return Some(d.and_time(ClockTime::MIN));
    }
    let mut fmt = String::new();
    let mut source = text.to_string();
    tokens(pattern, |token, literal| {
        if literal {
            fmt.push_str(&token.replace('%', "%%"));
            return;
        }
        fmt.push_str(match token {
            "YYYY" => "%Y",
            "YY" => "%y",
            "M" | "MM" => "%m",
            "D" | "DD" => "%d",
            "MMM" | "MMMM" => {
                if locale != "en" {
                    let mut names = (1..=12)
                        .map(|i| (localized(date(2020, i, 1), locale, true, token == "MMM"), i))
                        .collect::<Vec<_>>();
                    names.sort_by_key(|(k, _)| std::cmp::Reverse(k.len()));
                    if let Some((name, i)) = names.iter().find(|(s, _)| source.contains(s)) {
                        source = source.replacen(name, &i.to_string(), 1);
                    }
                    "%m"
                } else if token == "MMM" {
                    "%b"
                } else {
                    "%B"
                }
            }
            "ddd" => "%a",
            "dddd" => "%A",
            "HH" | "H" => "%H",
            "hh" | "h" => "%I",
            "mm" | "m" => "%M",
            "ss" | "s" => "%S",
            "SSS" => "%3f",
            "A" => "%p",
            "a" => "%P",
            _ => token,
        });
    });
    CalendarDateTime::parse_from_str(&source, &fmt)
        .ok()
        .or_else(|| {
            CalendarDate::parse_from_str(&source, &fmt)
                .ok()
                .map(|d| d.and_time(ClockTime::MIN))
        })
}
pub fn get_formatted_date(value: &DateValue, pattern: &str, settings: &DatesSettings) -> String {
    value.format(&settings.label_separator, |d| {
        format_date(*d, pattern, &settings.locale)
    })
}
pub fn get_week_formatter(value: &DateValue, pattern: &str, settings: &DatesSettings) -> String {
    let first = settings.first_day_of_week;
    let f = |d| format_date(d, pattern, &settings.locale);
    let start = |d| f(get_start_of_week(d, first));
    let end = |d| f(get_end_of_week(d, first));
    let sep = &settings.label_separator;
    match value {
        DatesValue::Range(Some(a), b) => {
            format!("{} {sep} {}", start(*a), b.map(end).unwrap_or_default())
        }
        _ => value.format(sep, |d| format!("{} {sep} {}", start(*d), end(*d))),
    }
}

#[component]
pub fn HiddenDatesInput(
    #[prop(into)] name: String,
    #[prop(optional, into)] form: String,
    #[prop(optional, into)] value: Signal<DateValue>,
    #[prop(optional, into)] date_time_value: Option<Signal<DateTimeValue>>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let text = move || {
        if let Some(dt) = date_time_value {
            dt.with(|v| v.format("–", |d| to_date_time_string(*d)))
        } else {
            value.with(|v| v.format("–", |d| to_date_string(*d)))
        }
        .trim_end()
        .to_owned()
    };
    view! {<input type="hidden" name=name form=crate::theme::opt(form) value=text disabled=move||disabled.get()/>}
}
