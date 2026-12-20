use super::{
    DatePicker, calendar::CalendarOptions, controls::control_class, time::bound, values::*,
};
use crate::{
    CloseButton, ScrollArea, ScrollAreaAutosize, SimpleGrid, classes as c, dom,
    floating::{FLOAT_CSS, Floating},
    input::{Field, RightSection},
    theme::*,
};
use chrono::{Datelike, Duration};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlInputElement, KeyboardEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateField {
    Day,
    Month,
    Year,
}
#[derive(Clone, Debug)]
pub struct TimePresetGroup {
    pub label: String,
    pub times: Vec<String>,
}
#[derive(Clone)]
pub struct SpinOptions {
    pub placeholders: [String; 6],
    pub labels: [String; 7],
    pub date_separator: String,
    pub time_separator: String,
    pub fields_order: [DateField; 3],
    pub hours_step: u32,
    pub minutes_step: u32,
    pub seconds_step: u32,
    pub min_hours_digits: usize,
    pub am_label: String,
    pub pm_label: String,
    pub min: String,
    pub max: String,
    pub time_bounds: Option<Signal<(String, String)>>,
    pub presets: Vec<TimePresetGroup>,
    pub close_dropdown_on_preset_select: bool,
    pub reverse_time_controls_list: bool,
    pub max_dropdown_content_height: f64,
    pub clear_label: String,
    pub calendar: CalendarOptions,
    pub paste_split: Option<Callback<String, String>>,
}
impl Default for SpinOptions {
    fn default() -> Self {
        Self {
            placeholders: ["--", "--", "----", "--", "--", "--"].map(str::to_owned),
            labels: [
                "Day", "Month", "Year", "Hours", "Minutes", "Seconds", "AM/PM",
            ]
            .map(str::to_owned),
            date_separator: "/".into(),
            time_separator: ":".into(),
            fields_order: [DateField::Day, DateField::Month, DateField::Year],
            hours_step: 1,
            minutes_step: 1,
            seconds_step: 1,
            min_hours_digits: 2,
            am_label: "AM".into(),
            pm_label: "PM".into(),
            min: String::new(),
            max: String::new(),
            time_bounds: None,
            presets: Vec::new(),
            close_dropdown_on_preset_select: false,
            reverse_time_controls_list: false,
            max_dropdown_content_height: 200.,
            clear_label: "Clear".into(),
            calendar: Default::default(),
            paste_split: None,
        }
    }
}

const DAY: usize = 0;
const MONTH: usize = 1;
const YEAR: usize = 2;
const HOURS: usize = 3;
const MINUTES: usize = 4;
const SECONDS: usize = 5;
const AMPM: usize = 6;
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Parts([Option<u32>; 7]);
impl Parts {
    fn date(self) -> Option<CalendarDate> {
        let year = self.0[YEAR]?;
        if year < 1000 {
            return None;
        }
        CalendarDate::from_ymd_opt(year as i32, self.0[MONTH]?, self.0[DAY]?)
    }
    fn set_date(&mut self, d: CalendarDate) {
        self.0[DAY] = Some(d.day());
        self.0[MONTH] = Some(d.month());
        self.0[YEAR] = Some(d.year() as u32);
    }
    fn day_max(self) -> u32 {
        let Some(m) = self.0[MONTH].filter(|m| (1..=12).contains(m)) else {
            return 31;
        };
        let start = date(
            self.0[YEAR].filter(|v| *v >= 1000).unwrap_or(2000) as i32,
            m,
            1,
        );
        (shift_month(start, 1) - Duration::days(1)).day()
    }
}
#[derive(Clone, Copy)]
struct Spin {
    options: StoredValue<SpinOptions>,
    styles: StoredValue<Styles>,
    root: NodeRef<leptos::html::Div>,
    value: RwSignal<String>,
    on_change: Option<Callback<String>>,
    parts: RwSignal<Parts>,
    calendar: RwSignal<DateValue>,
    page: RwSignal<CalendarDate>,
    mask: bool,
    with_time: bool,
    seconds: bool,
    twelve: bool,
    duration: bool,
    allow_deselect: bool,
    dropdown: bool,
    open: RwSignal<bool>,
    disabled: Signal<bool>,
    readonly: Signal<bool>,
    order: StoredValue<Vec<usize>>,
    last: StoredValue<String>,
}
impl Spin {
    fn parse(self, text: &str) -> Parts {
        let mut p = Parts::default();
        let text = text.trim();
        let t = if self.mask {
            let (ds, time) = text.split_once([' ', 'T']).unwrap_or((text, ""));
            if let Ok(day) = CalendarDate::parse_from_str(ds, "%Y-%m-%d") {
                p.set_date(day);
            } else {
                let sep = self.options.with_value(|o| o.date_separator.clone());
                let fields = if sep.is_empty() && ds.len() == 8 && ds.is_ascii() {
                    let mut chunks = ds;
                    self.order.with_value(|order| {
                        order
                            .iter()
                            .take(3)
                            .map(|i| {
                                let (field, rest) = chunks.split_at(if *i == YEAR { 4 } else { 2 });
                                chunks = rest;
                                field
                            })
                            .collect::<Vec<_>>()
                    })
                } else if !sep.is_empty() {
                    ds.split(&sep).collect()
                } else {
                    Vec::new()
                };
                if fields.len() == 3 {
                    self.order.with_value(|order| {
                        for (i, part) in fields.into_iter().enumerate() {
                            p.0[order[i]] = part.parse().ok();
                        }
                    });
                }
            }
            time
        } else {
            text
        };
        if !self.with_time {
            return p;
        }
        let mut t = t.trim();
        let period = self.options.with_value(|o| {
            [&o.am_label, &o.pm_label]
                .into_iter()
                .enumerate()
                .find_map(|(i, label)| {
                    let at = t.len().checked_sub(label.len())?;
                    if !label.is_empty() && t.get(at..)?.eq_ignore_ascii_case(label) {
                        t = t[..at].trim_end();
                        Some(i as u32)
                    } else {
                        None
                    }
                })
        });
        let sep = self.options.with_value(|o| o.time_separator.clone());
        let formatted;
        if !t.contains(':') && !t.is_empty() {
            formatted = if sep.is_empty() && matches!(t.len(), 4 | 6) && t.is_ascii() {
                (0..t.len())
                    .step_by(2)
                    .map(|i| &t[i..i + 2])
                    .collect::<Vec<_>>()
                    .join(":")
            } else if !sep.is_empty() {
                t.replace(&sep, ":")
            } else {
                t.to_owned()
            };
            t = &formatted;
        }
        let mut digits = t.split(':');
        let mut hour = digits.next().and_then(|v| v.parse::<u32>().ok());
        if let Some(h) = hour {
            let h = if let Some(pm) = period {
                if !(1..=12).contains(&h) {
                    return p;
                }
                h % 12 + pm * 12
            } else {
                h
            };
            if self.twelve && h <= 23 {
                hour = Some((h + 11) % 12 + 1);
                p.0[AMPM] = Some((h >= 12) as u32);
            } else {
                hour = Some(h);
            }
        }
        p.0[HOURS] = hour.filter(|h| self.duration || *h <= 23);
        p.0[MINUTES] = digits
            .next()
            .and_then(|v| v.parse().ok())
            .filter(|m| *m < 60);
        p.0[SECONDS] = digits
            .next()
            .and_then(|v| v.parse().ok())
            .filter(|s| *s < 60);
        if self.seconds && p.0[SECONDS].is_none() && p.0[MINUTES].is_some() {
            p.0[SECONDS] = Some(0);
        }
        p
    }
    fn format(self, p: Parts) -> Option<String> {
        let mut result = if self.mask {
            to_date_string(p.date()?)
        } else {
            String::new()
        };
        if self.with_time {
            if self.mask {
                result.push(' ');
            }
            let mut h = p.0[HOURS]?;
            if self.twelve {
                if !(1..=12).contains(&h) {
                    return None;
                }
                h = h % 12 + p.0[AMPM]? * 12;
            } else if !self.duration && h >= 24 {
                return None;
            }
            let minutes = p.0[MINUTES]?;
            let seconds = if self.seconds { p.0[SECONDS]? } else { 0 };
            if minutes >= 60 || seconds >= 60 {
                return None;
            }
            let digits = self.options.with_value(|o| o.min_hours_digits);
            result.push_str(&format!("{h:0digits$}:{minutes:02}"));
            if self.seconds || self.mask {
                result.push_str(&format!(":{seconds:02}"));
            }
        }
        Some(result)
    }
    fn set_parts(self, p: Parts, emit: bool) {
        self.parts.set(p);
        if self.mask {
            let d = p.date();
            if self.calendar.with_untracked(|v| v.first().copied() != d) {
                self.calendar.set(DateValue::Single(d));
            }
            if let Some(d) = d
                && self.page.get_untracked() != d
            {
                self.page.set(d);
            }
        }
        if emit && self.allowed(p) {
            let value = self.format(p).unwrap_or_default();
            self.last.set_value(value.clone());
            if self.value.with_untracked(|old| *old != value) {
                self.value.set(value.clone());
                if let Some(f) = self.on_change {
                    f.run(value);
                }
            }
        }
    }
    fn allowed(self, p: Parts) -> bool {
        !self.mask
            || p.date().is_none_or(|day| {
                self.options.with_value(|o| {
                    clamp_date(o.calendar.min_date, o.calendar.max_date, day) == day
                })
            })
    }
    fn change(self, index: usize, val: Option<u32>) {
        let mut next = self.parts.get_untracked();
        next.0[index] = val;
        if self.mask && matches!(index, MONTH | YEAR) && next.0[YEAR].is_none_or(|v| v >= 1000) {
            next.0[DAY] = next.0[DAY].map(|day| day.min(next.day_max()));
        }
        self.set_parts(next, true);
    }
    fn limits(self, index: usize) -> (u32, u32, u32) {
        self.options.with_value(|o| match index {
            DAY => (1, self.parts.get_untracked().day_max(), 1),
            MONTH => (1, 12, 1),
            YEAR => (1, 9999, 1),
            HOURS => (
                self.twelve as u32,
                if self.twelve {
                    12
                } else if self.duration {
                    u32::MAX
                } else {
                    23
                },
                o.hours_step.max(1),
            ),
            MINUTES => (0, 59, o.minutes_step.max(1)),
            SECONDS => (0, 59, o.seconds_step.max(1)),
            _ => (0, 1, 1),
        })
    }
    fn focus(self, current: usize, step: i32) {
        let index = self
            .order
            .with_value(|v| v.iter().position(|j| *j == current).unwrap_or(0) as i32)
            + step;
        if index < 0 {
            return;
        }
        if let Some(root) = self.root.get_untracked()
            && let Ok(nodes) = root.query_selector_all("[data-spin]")
            && let Some(el) = nodes.item(index as u32)
        {
            dom::focus(el.unchecked_ref());
            if let Some(input) = el.dyn_ref::<HtmlInputElement>() {
                input.select();
            }
        }
    }
    fn text(self, index: usize) -> String {
        let Some(x) = self.parts.get().0[index] else {
            return String::new();
        };
        if index == AMPM {
            return self.options.with_value(|o| {
                if x == 0 {
                    o.am_label.clone()
                } else {
                    o.pm_label.clone()
                }
            });
        }
        let digits = if index == YEAR {
            4
        } else if index == HOURS {
            self.options.with_value(|o| o.min_hours_digits)
        } else {
            2
        };
        format!("{x:0digits$}")
    }
    fn input(self, index: usize, input: HtmlInputElement) {
        if self.locked() {
            return;
        }
        let raw = input.value();
        let digits = raw.chars().filter(char::is_ascii_digit).collect::<String>();
        if digits.is_empty() {
            self.change(index, None);
            input.set_value("");
            return;
        }
        let (min, max, _) = self.limits(index);
        let max = if index == DAY { 31 } else { max };
        let mut parsed = 0u32;
        for b in digits.bytes() {
            let next = u32::from(b - b'0');
            parsed = parsed
                .checked_mul(10)
                .and_then(|n| n.checked_add(next))
                .filter(|n| *n <= max)
                .unwrap_or(next);
        }
        if !(self.mask && index < 3 && parsed == 0) {
            parsed = parsed.clamp(min, max);
        }
        self.change(index, Some(parsed));
        input.set_value(&untrack(|| self.text(index)));
        if index == YEAR {
            if parsed >= 1000 {
                self.focus(index, 1);
            }
        } else if !(index == HOURS && self.duration) && (parsed > max / 10 || raw.starts_with("00"))
        {
            self.focus(index, 1);
        }
    }
    fn locked(self) -> bool {
        self.disabled.get_untracked() || self.readonly.get_untracked()
    }
    fn key(self, index: usize, e: KeyboardEvent) {
        if self.locked() || e.is_composing() || e.ctrl_key() || e.meta_key() || e.alt_key() {
            return;
        }
        let (min, max, step) = self.limits(index);
        let upper = max.saturating_sub(step - 1).max(min);
        let value = self.parts.get_untracked().0[index];
        let key = e.key();
        let selected = e
            .target()
            .and_then(|v| v.dyn_into::<HtmlInputElement>().ok())
            .is_some_and(|input| {
                input.selection_start().ok().flatten() != input.selection_end().ok().flatten()
            });
        match key.as_str() {
            "ArrowRight" => self.focus(index, 1),
            "ArrowLeft" => self.focus(index, -1),
            "ArrowUp" => self.change(
                index,
                Some(value.map_or(min, |v| v.saturating_add(step).clamp(min, upper))),
            ),
            "ArrowDown" => self.change(
                index,
                Some(
                    value.map_or(if max == u32::MAX { min } else { upper }, |v| {
                        v.saturating_sub(step).clamp(min, upper)
                    }),
                ),
            ),
            "Home" => self.change(index, Some(min)),
            "End" if max != u32::MAX => self.change(index, Some(max)),
            "Backspace" | "Delete" => {
                if value.is_some() {
                    self.change(index, None);
                } else {
                    self.focus(index, -1);
                }
            }
            "Escape" => self.open.set(false),
            "0" if !selected && value == Some(0) => self.focus(index, 1),
            k if index == AMPM => {
                let key = k.to_lowercase();
                if let Some(v) = self.options.with_value(|o| {
                    if o.am_label.to_lowercase().starts_with(&key) {
                        Some(0)
                    } else if o.pm_label.to_lowercase().starts_with(&key) {
                        Some(1)
                    } else {
                        None
                    }
                }) {
                    self.change(index, Some(v));
                } else {
                    return;
                }
            }
            k if self.options.with_value(|o| {
                k == if index < 3 {
                    &o.date_separator
                } else {
                    &o.time_separator
                }
            }) =>
            {
                if value.is_some() && !selected {
                    self.focus(index, 1);
                }
            }
            _ => return,
        }
        e.stop_propagation();
        e.prevent_default();
    }
    fn paste(self, e: web_sys::ClipboardEvent) {
        if self.locked() {
            return;
        }
        if let Some(text) = e
            .clipboard_data()
            .and_then(|data| data.get_data("text/plain").ok())
        {
            let text = self
                .options
                .with_value(|o| o.paste_split)
                .map_or_else(|| text.clone(), |f| f.run(text.clone()));
            let p = self.parse(&text);
            if self.format(p).is_some() {
                e.prevent_default();
                if self.allowed(p) {
                    self.set_parts(p, true);
                }
            } else if !text.chars().all(|c| c.is_ascii_digit()) || text.len() > 4 {
                e.prevent_default();
            }
        }
    }
    fn blur(self) {
        // Removing a focused popover can fire focusout after its reactive owner is disposed.
        let Some(mut current) = self.parts.try_get_untracked() else {
            return;
        };
        self.open.set(false);
        if self.duration || self.locked() {
            return;
        }
        if self.mask {
            current.0[DAY] = current.0[DAY].map(|day| day.min(current.day_max()));
            if let Some(d) = current.date() {
                current.set_date(
                    self.options
                        .with_value(|o| clamp_date(o.calendar.min_date, o.calendar.max_date, d)),
                );
                self.set_parts(current, true);
            }
            return;
        }
        if let Some(s) = self.format(current) {
            let value = self.options.with_value(|o| {
                if let Some(bounds) = o.time_bounds {
                    bounds.with_untracked(|(min, max)| bound(&s, min, max, self.seconds))
                } else {
                    bound(&s, &o.min, &o.max, self.seconds)
                }
            });
            if value != s {
                self.set_parts(self.parse(&value), true);
            }
        }
    }
    fn field(self, index: usize, id: Option<String>) -> AnyView {
        let o = self.options.get_value();
        let size = o.min_hours_digits;
        let label = opt(o.labels[index].clone());
        let class = self.styles.with_value(|s| {
            s.classes(
                "field",
                if self.mask {
                    c::masked_date_input::FIELD
                } else {
                    c::time_picker::FIELD
                },
            )
        });
        let first = id.is_some();
        if index == AMPM {
            if self.dropdown && !self.mask {
                return view!{<input class=class data-spin=index data-am-pm="true" tabindex="-1" aria-label=label
                    size={o.am_label.len().max(o.pm_label.len())+1} prop:value=move||self.text(index)
                    disabled=move||self.disabled.get() readonly=move||self.readonly.get()
                    on:keydown=move|e|self.key(index,e) on:paste=move|e|self.paste(e)
                    on:input=move|e|{event_target::<HtmlInputElement>(&e).set_value(&untrack(||self.text(index)));}
                    on:focus=move|e|{event_target::<HtmlInputElement>(&e).select();}
                    on:click=move|e|{e.stop_propagation();event_target::<HtmlInputElement>(&e).select();}/>}.into_any();
            }
            let pm = o.pm_label.clone();
            return view!{<select class=class data-spin=index data-am-pm="true" tabindex="-1" aria-label=label
                disabled=move||self.disabled.get()||self.readonly.get() prop:value=move||self.text(index)
                on:keydown=move|e|self.key(index,e) on:change=move|e|{
                    let text=event_target_value(&e);self.change(index,if text.is_empty(){None}else{Some((text==pm)as u32)});
                } on:click=move|e|e.stop_propagation()>
                <option value="">"--"</option>
                <option value=o.am_label.clone()>{o.am_label.clone()}</option><option value=o.pm_label.clone()>{o.pm_label.clone()}</option>
            </select>}.into_any();
        }
        let placeholder = if self.duration && index == HOURS && o.placeholders[index] == "--" {
            "-".repeat(size)
        } else {
            o.placeholders[index].clone()
        };
        let max = move || {
            if index == DAY {
                self.parts.get().day_max()
            } else {
                self.limits(index).1
            }
        };
        let val = move || self.parts.get().0[index];
        let styles = self.styles.with_value(|s| s.css("field", ""));
        view!{<input id=id type="text" role="spinbutton" aria-label=label aria-valuemin=self.limits(index).0 aria-valuemax=move||(max()!=u32::MAX).then(max)
            aria-valuenow=move||val().unwrap_or(0) data-empty=move||flag(val().is_none()) aria-invalid=move||flag(index==DAY&&val().is_some_and(|v|v>max()))
            inputmode="numeric" placeholder=placeholder class=class data-spin=index tabindex=(!first).then_some(-1)
            style=styles style:width=move||if index==YEAR{Some("calc(4ch + 0.3em)".to_string())}else if index==HOURS&&self.duration{Some(format!("calc({}ch + 0.3em)",size.max(self.text(index).len())))}else{None}
            prop:value=move||self.text(index) disabled=move||self.disabled.get() readonly=move||self.readonly.get()
            on:keydown=move|e|self.key(index,e) on:paste=move|e|self.paste(e)
            on:input=move|e|self.input(index,event_target::<HtmlInputElement>(&e))
            on:focus=move|e|{event_target::<HtmlInputElement>(&e).select();}
            on:click=move|e|{e.stop_propagation();event_target::<HtmlInputElement>(&e).select();}
            on:mousedown=move|e|{e.stop_propagation();if e.button()==0{e.prevent_default();let _=event_target::<HtmlInputElement>(&e).focus();}}
        />}.into_any()
    }
    fn list(self, index: usize) -> AnyView {
        use c::time_picker as css;
        let o = self.options.get_value();
        let styles = self.styles.get_value();
        let (min, max, step) = self.limits(index);
        let mut values = (min..=max).step_by(step as usize).collect::<Vec<_>>();
        if o.reverse_time_controls_list && index != AMPM {
            values.reverse();
        }
        let items=values.into_iter().map(|v|{
            let label=if index==AMPM{if v==0{o.am_label.clone()}else{o.pm_label.clone()}}else{format!("{v:02}")};
            view!{<button type="button" class=control_class(&styles,"control",css::CONTROL) tabindex="-1"
                data-value=if index==AMPM{label.clone()}else{v.to_string()}
                data-active=move||flag(self.parts.get().0[index]==Some(v))
                on:click=move|_|{self.change(index,Some(v));self.focus(index,0);}>{label.clone()}</button>}
        }).collect_view();
        let class = styles.classes("controlsList", css::CONTROLS_LIST);
        let styles = Styles::default().class(
            "root",
            styles.classes("scrollarea", "mantine-TimePicker-scrollarea"),
        );
        let node = NodeRef::<leptos::html::Div>::new();
        Effect::new(move |_| {
            let Some(value) = self.parts.get().0[index] else {
                return;
            };
            let Some(viewport) = node.get() else {
                return;
            };
            let target = if index == AMPM {
                "[data-active]".to_owned()
            } else {
                format!("[data-value='{value}']")
            };
            request_animation_frame(move || {
                if let Ok(Some(el)) = viewport.query_selector(&target) {
                    let rect = el.get_bounding_client_rect();
                    let container = viewport.get_bounding_client_rect();
                    let delta = (rect.top() - container.top()).min(0.)
                        + (rect.bottom() - container.bottom()).max(0.);
                    if delta != 0. {
                        viewport.set_scroll_top(viewport.scroll_top() + delta.round() as i32);
                    }
                }
            });
        });
        view!{<ScrollArea styles viewport_ref=node kind="never" height=o.max_dropdown_content_height.to_string()><div class=class>{items}</div></ScrollArea>}.into_any()
    }
    fn dropdown_content(self) -> AnyView {
        use c::time_picker as css;
        let o = self.options.get_value();
        let styles = self.styles.get_value();
        if self.mask {
            let on_change = Callback::new(move |v: DateValue| {
                let mut p = self.parts.get_untracked();
                if let Some(d) = v.first() {
                    p.set_date(*d);
                } else {
                    p = Parts::default();
                }
                self.set_parts(p, true);
                self.open.set(false);
            });
            let mut options = o.calendar;
            options.prevent_focus = true;
            return view!{<DatePicker date=self.page value=self.calendar on_change options allow_deselect=self.allow_deselect/>}.into_any();
        }
        if o.presets.is_empty() {
            return view!{<div class=styles.classes("controlsListGroup",css::CONTROLS_LIST_GROUP)>
                {self.list(HOURS)}{self.list(MINUTES)}{self.seconds.then(||self.list(SECONDS))}{self.twelve.then(||self.list(AMPM))}
            </div>}.into_any();
        }
        let groups=o.presets.into_iter().map(|g|{
            let controls=g.times.into_iter().map(|s|{
                let p=self.parse(&s);
                let label=parse_time(&s).map(|t|format_time(t,self.twelve,self.seconds,&o.am_label,&o.pm_label));
                view!{<button type="button" class=control_class(&styles,"presetControl",css::PRESET_CONTROL) tabindex="-1"
                    data-active=move||flag(self.parts.get()==p) on:click=move|_|{self.set_parts(p,true);if o.close_dropdown_on_preset_select{self.open.set(false);}}>
                    {label}</button>}
            }).collect_view();
            view!{<div class=styles.classes("presetsGroup",css::PRESETS_GROUP)>
                {opt(g.label).map(|text|view!{<div class=styles.classes("presetsGroupLabel",css::PRESETS_GROUP_LABEL)>{text}</div>})}<SimpleGrid cols=if self.seconds{2}else{3} spacing="4">{controls}</SimpleGrid>
            </div>}
        }).collect_view();
        view!{<ScrollAreaAutosize kind="never" max_height=o.max_dropdown_content_height.to_string()><div class=styles.classes("presetsRoot","mantine-TimePicker-presetsRoot")>{groups}</div></ScrollAreaAutosize>}.into_any()
    }
    fn render(self, field: Field, name: String, form: String, clearable: bool) -> AnyView {
        let o = self.options.get_value();
        let order = self.order.get_value();
        let first = order[0];
        let items=order.into_iter().enumerate().map(|(i,index)|{
            let sep=if i==0||index==AMPM{None}else if index<3{Some((c::masked_date_input::DATE_SEPARATOR,o.date_separator.clone()))}
                else if index==HOURS{Some((c::masked_date_input::DATE_SEPARATOR,"\u{a0}".into()))}
                else{Some((if self.mask{c::masked_date_input::TIME_SEPARATOR}else{""},o.time_separator.clone()))};
            view!{{sep.map(|(class,text)|view!{<span class=class>{text}</span>})}{self.field(index,(i==0).then(||field.id.clone()))}}
        }).collect_view();
        let click = move || {
            if !self.locked() && self.dropdown {
                self.open.set(true);
            }
        };
        let group = field.styles.classes(
            "fieldsGroup",
            if self.mask {
                c::masked_date_input::FIELDS_GROUP
            } else {
                c::time_picker::FIELDS_GROUP
            },
        );
        let root = field.styles.classes(
            "fieldsRoot",
            if self.mask {
                c::masked_date_input::FIELDS_ROOT
            } else {
                c::time_picker::FIELDS_ROOT
            },
        );
        let label = (self.mask && !field.label.is_empty()).then(|| format!("{}-label", field.id));
        let control = view! {<div class=field.class("input",c::input::INPUT) style=field.styles.css("input","") data-variant=field.variant.clone()
            aria-describedby=field.described() data-disabled=move||flag(self.disabled.get()) data-error=move||flag(!field.error.with(String::is_empty))
            on:click=move|_|{self.focus(first,0);click();} on:mousedown=move|e|e.prevent_default() on:focusin=move|_|click()
            on:focusout=move|e|{
                let inside=e.related_target().and_then(|v|v.dyn_into::<web_sys::Node>().ok()).is_some_and(|el|self.root.get_untracked().is_some_and(|r|r.contains(Some(&el))));
                if !inside{self.blur();}
            }>
            <div node_ref=self.root class=root dir="ltr"><div class=group role=self.mask.then_some("group") aria-labelledby=label>{items}</div></div>
            <input type="hidden" name=opt(name) form=opt(form) value=move||self.value.get() disabled=move||self.disabled.get()/>
        </div>};
        let size = field.size.clone();
        let clear_label = o.clear_label;
        let clear = RightSection::when(
            move || {
                clearable
                    && !self.disabled.get()
                    && !self.readonly.get()
                    && self.parts.get().0.iter().any(Option::is_some)
            },
            move || {
                view! {
                    <CloseButton variant="transparent" size=size.clone() attr:aria-label=clear_label.clone()
                        on:mousedown=move|e|e.prevent_default() on:click=move|_|self.set_parts(Parts::default(),true)/>
                }
            },
        );
        let main = field.wrap(control.into_any(), None, clear, false, false);
        let node = NodeRef::new();
        let mut pop = Floating::at(format!("{}-wrapper", field.id), "bottom-start");
        pop.max_height = f64::INFINITY;
        pop.width = String::new();
        pop.attach(
            node,
            self.open.into(),
            Callback::new(move |_| self.open.set(false)),
        );
        let class = field.styles.classes(
            "dropdown",
            &join(&[
                c::popover::DROPDOWN,
                if self.mask {
                    "mantine-MaskedDateInput-dropdown"
                } else {
                    c::time_picker::DROPDOWN
                },
            ]),
        );
        view!{{main}{move||(self.dropdown&&self.open.get()).then(||view!{
            <div class=class.clone() popover="manual" node_ref=node style=FLOAT_CSS on:mousedown=move|e|e.prevent_default()>{self.dropdown_content()}</div>
        })}}.into_any()
    }
}

macro_rules! spin_input {
    ($component:ident,$mask:literal) => {
        #[component]
        pub fn $component(
            #[prop(optional)] value: Option<RwSignal<String>>,
            #[prop(optional, into)] default_value: String,
            #[prop(optional)] on_change: Option<Callback<String>>,
            #[prop(optional)] opened: Option<RwSignal<bool>>,
            #[prop(default=$mask)] with_dropdown: bool,
            #[prop(optional)] clearable: bool,
            #[prop(optional)] allow_deselect: Option<bool>,
            #[prop(optional)] min_date: Option<CalendarDate>,
            #[prop(optional)] max_date: Option<CalendarDate>,
            #[prop(optional, into)] date_separator: Option<String>,
            #[prop(optional, into)] time_separator: Option<String>,
            #[prop(optional)] with_time: bool,
            #[prop(optional)] with_seconds: bool,
            #[prop(default = "24h")] format: &'static str,
            #[prop(default = "time")] kind: &'static str,
            #[prop(optional)] hours_step: Option<u32>,
            #[prop(optional)] minutes_step: Option<u32>,
            #[prop(optional)] seconds_step: Option<u32>,
            #[prop(optional, into)] min: Option<String>,
            #[prop(optional, into)] max: Option<String>,
            #[prop(optional)] presets: Option<Vec<TimePresetGroup>>,
            #[prop(optional)] fields_order: Option<[DateField; 3]>,
            #[prop(optional)] options: SpinOptions,
            #[prop(optional, into)] name: String,
            #[prop(optional, into)] form: String,
            #[prop(optional, into)] id: Option<String>,
            #[prop(optional, into)] label: String,
            #[prop(optional, into)] description: String,
            #[prop(optional, into)] error: Signal<String>,
            #[prop(optional, into)] success: Signal<String>,
            #[prop(optional, into)] disabled: Signal<bool>,
            #[prop(optional, into)] readonly: Signal<bool>,
            #[prop(optional)] required: bool,
            #[prop(default="sm".into(),into)] size: String,
            #[prop(default="default".into(),into)] variant: String,
            #[prop(optional, into)] radius: String,
            #[prop(optional)] styles: Styles,
        ) -> impl IntoView {
            let value = value.unwrap_or_else(|| RwSignal::new(default_value));
            let mask = $mask;
            let mut o = options;
            if let Some(v) = fields_order {
                o.fields_order = v;
            }
            o.calendar.min_date = min_date.or(o.calendar.min_date);
            o.calendar.max_date = max_date.or(o.calendar.max_date);
            if let Some(v) = date_separator {
                o.date_separator = v;
            }
            if let Some(v) = time_separator {
                o.time_separator = v;
            }
            if let Some(v) = hours_step {
                o.hours_step = v;
            }
            if let Some(v) = minutes_step {
                o.minutes_step = v;
            }
            if let Some(v) = seconds_step {
                o.seconds_step = v;
            }
            if let Some(v) = min {
                o.min = v;
            }
            if let Some(v) = max {
                o.max = v;
            }
            if let Some(v) = presets {
                o.presets = v;
            }
            let duration = !mask && kind == "duration";
            let with_time = !mask || with_time;
            let twelve = with_time && format == "12h" && !duration;
            let mut order = Vec::new();
            if mask {
                order.extend(o.fields_order.map(|f| match f {
                    DateField::Day => DAY,
                    DateField::Month => MONTH,
                    DateField::Year => YEAR,
                }));
            }
            if with_time {
                order.extend([HOURS, MINUTES]);
                if with_seconds {
                    order.push(SECONDS);
                }
                if twelve {
                    order.push(AMPM);
                }
            }
            let field = Field {
                name: stringify!($component),
                id: id.unwrap_or_else(|| crate::theme::id("spin")),
                size,
                radius,
                variant,
                label,
                description,
                error,
                success,
                disabled,
                required,
                styles: styles.resolve(stringify!($component)),
            };
            let initial = value.get_untracked();
            let state = Spin {
                options: StoredValue::new(o),
                styles: StoredValue::new(field.styles.clone()),
                root: NodeRef::new(),
                value,
                on_change,
                parts: RwSignal::new(Parts::default()),
                calendar: RwSignal::new(DateValue::default()),
                page: RwSignal::new(today()),
                mask,
                with_time,
                seconds: with_seconds && with_time,
                twelve,
                duration,
                allow_deselect: allow_deselect.unwrap_or(clearable),
                dropdown: with_dropdown && !duration,
                open: opened.unwrap_or_else(|| RwSignal::new(false)),
                disabled,
                readonly,
                order: StoredValue::new(order),
                last: StoredValue::new(initial.clone()),
            };
            state.set_parts(state.parse(&initial), false);
            Effect::new(move |_| {
                let external = value.get();
                if external != state.last.get_value() {
                    state.set_parts(state.parse(&external), false);
                    state.last.set_value(external);
                }
                if disabled.get() || readonly.get() {
                    state.open.set(false);
                }
            });
            state.render(field, name, form, clearable)
        }
    };
}
spin_input!(TimePicker, false);
spin_input!(MaskedDateInput, true);
