use super::{
    calendar::*,
    controls::named,
    input::{PickerField, Visibility},
    spin::*,
    values::*,
};
use crate::{ActionIcon, CheckIcon, Text, classes as c, dom, input::Field, theme::*};
use leptos::prelude::*;

#[derive(Clone, Copy)]
struct DateTimeState {
    value: RwSignal<DateTimeValue>,
    changed: Option<Callback<DateTimeValue>>,
    submit: Option<Callback<()>>,
    min: Option<CalendarDateTime>,
    max: Option<CalendarDateTime>,
    visibility: Option<Visibility>,
    seconds: bool,
    range: bool,
}
impl DateTimeState {
    fn end_point(self, end: bool) -> Option<CalendarDateTime> {
        self.value.with(|v| {
            if end && let DateTimeValue::Range(_, b) = v {
                *b
            } else {
                v.first().copied()
            }
        })
    }
    fn time(self, end: bool) -> String {
        self.end_point(end)
            .map(|d| format_time(d.time(), false, self.seconds, "", ""))
            .unwrap_or_default()
    }
    fn update(self, v: DateTimeValue) {
        if self.value.with_untracked(|old| *old == v) {
            return;
        }
        self.value.set(v.clone());
        if let Some(f) = self.changed {
            f.run(v);
        }
    }
    fn clear(self) {
        self.update(DateTimeValue::empty(if self.range {
            DatePickerType::Range
        } else {
            DatePickerType::Single
        }));
    }
    fn change_time(self, end: bool, text: String) {
        let Some(time) = parse_time(&text) else {
            return;
        };
        let mut v = self.value.get_untracked();
        match &mut v {
            DateTimeValue::Single(d) => {
                *d = Some(d.unwrap_or_else(local_now).date().and_time(time))
            }
            DateTimeValue::Range(a, b) => {
                let field = if end { b } else { a };
                if let Some(d) = field {
                    *d = d.date().and_time(time);
                }
            }
            DateTimeValue::Multiple(_) => return,
        }
        self.update(v);
    }
    fn finish(self) {
        let v = self.value.get_untracked();
        if matches!(v, DateTimeValue::Range(Some(_), None)) {
            self.clear();
        } else {
            self.update(v.map(|d| clamp_date(self.min, self.max, *d)));
        }
    }
    fn submit(self) {
        self.finish();
        if let Some(visible) = self.visibility {
            visible.close();
        }
        if let Some(f) = self.submit {
            f.run(());
        }
    }
}

#[derive(Clone)]
struct Editor {
    state: DateTimeState,
    formatted: Signal<String>,
    options: CalendarOptions,
    size: String,
    styles: Styles,
    name: &'static str,
    page: Option<RwSignal<CalendarDate>>,
    level: Option<RwSignal<CalendarLevel>>,
    default_level: CalendarLevel,
    default_date: Option<CalendarDate>,
    default_time_value: String,
    presets: Vec<DatePreset<CalendarDateTime>>,
    allow_single: bool,
    time_picker_props: SpinOptions,
    end_time_picker_props: SpinOptions,
    time_format: &'static str,
    submit_label: String,
}
impl Editor {
    fn draw(&self) -> AnyView {
        use c::date_time_picker as modal;
        use c::inline_date_time_picker as inline;
        let state = self.state;
        let name = self.name;
        let inline = state.visibility.is_none();
        let styles = &self.styles;
        let class = |part: &str, a: &str, b: &str| {
            styles.classes(part, &named(if inline { a } else { b }, name, part))
        };
        let mut options = self.options.clone();
        let dates = RwSignal::new(state.value.with_untracked(|v| v.map(|d| d.date())));
        let first = dates.with_untracked(|v| v.first().copied());
        let page =
            self.page.unwrap_or_else(|| {
                RwSignal::new(first.or(self.default_date).unwrap_or_else(|| {
                    get_default_clamped_date(options.min_date, options.max_date)
                }))
            });
        let level = self
            .level
            .unwrap_or_else(|| RwSignal::new(self.default_level));
        let mut selection =
            Selection::new(Some(dates), None, DatePickerType::Single, DateUnit::Day);
        selection.allow_single = self.allow_single;
        let initial = |end| {
            RwSignal::new(if self.default_time_value.is_empty() {
                untrack(|| state.time(end))
            } else {
                self.default_time_value.clone()
            })
        };
        let start = initial(false);
        let end = initial(true);
        Effect::new(move |previous: Option<DateTimeValue>| {
            let next = state.value.get();
            if previous.is_some() {
                let days = next.map(|d| d.date());
                if dates.get_untracked() != days {
                    dates.set(days);
                }
                if start.get_untracked() != state.time(false) {
                    start.set(state.time(false));
                }
                if state.range && end.get_untracked() != state.time(true) {
                    end.set(state.time(true));
                }
            }
            next
        });
        let start_id = StoredValue::new(id("date-hours"));
        let default_time = parse_time(&self.default_time_value);
        selection.on_change = Some(Callback::new(move |v: DateValue| {
            let mut index = 0;
            let result = v.map(|d| {
                let text = if index == 0 { start } else { end }.get_untracked();
                index += 1;
                let dt = clamp_date(state.min, state.max, d.and_time(ClockTime::default()));
                parse_time(&text)
                    .or(default_time)
                    .map(|t| dt.date().and_time(t))
                    .unwrap_or(dt)
            });
            let focus = result.complete();
            state.update(result);
            if focus && let Some(el) = document().get_element_by_id(&start_id.get_value()) {
                dom::focus(&el);
            }
        }));
        let preset_dates = self
            .presets
            .iter()
            .map(|p| DatePreset::new(&p.label, p.value.map(|d| d.date())))
            .collect();
        if !self.presets.is_empty() {
            let presets = StoredValue::new(self.presets.clone());
            options.on_preset_select = Some(Callback::new(move |i: usize| {
                state.update(presets.with_value(|v| v[i].value.clone()));
            }));
        }
        let calendar = CalendarModel::new(
            options,
            self.size.clone(),
            styles.clone(),
            name,
            ViewMode::Calendar,
            page,
            level,
            selection,
        )
        .render(preset_dates);
        let time_input = |is_end: bool| {
            let mut props = if is_end {
                self.end_time_picker_props.clone()
            } else {
                self.time_picker_props.clone()
            };
            let min = props.min.clone();
            let max = props.max.clone();
            props.time_bounds = Some(Signal::derive(move || {
                let day = state.end_point(is_end).map(|dt| dt.date());
                let bound = |dt: Option<CalendarDateTime>, override_value: &str| {
                    if !override_value.is_empty() {
                        return override_value.to_owned();
                    }
                    dt.filter(|dt| Some(dt.date()) == day)
                        .map(|d| format_time(d.time(), false, state.seconds, "", ""))
                        .unwrap_or_default()
                };
                (bound(state.min, &min), bound(state.max, &max))
            }));
            let (part, root) = if state.range {
                (
                    "rangeTimeInput",
                    class(
                        "rangeTimeInput",
                        inline::RANGE_TIME_INPUT,
                        modal::RANGE_TIME_INPUT,
                    ),
                )
            } else {
                (
                    "timeInput",
                    class("timeInput", inline::TIME_INPUT, modal::TIME_INPUT),
                )
            };
            let time_styles = Styles::default()
                .class("root", root)
                .style("root", styles.css(part, ""));
            let field_id = if is_end {
                id("date-end-hours")
            } else {
                start_id.get_value()
            };
            view! {<TimePicker value=if is_end{end}else{start} id=field_id format=self.time_format
            with_seconds=state.seconds options=props size=self.size.clone() styles=time_styles
            on_change=Callback::new(move|s|state.change_time(is_end,s))
            on:keydown=move|e|if e.key()=="Enter"&&!e.is_composing(){e.prevent_default();state.submit();}/>}
        };
        let submit_styles = Styles::default()
            .class("root", class("submitButton", "", ""))
            .style("root", styles.css("submitButton", ""));
        let submit = view! {<ActionIcon size=format!("input-{}",self.size) variant="default" styles=submit_styles
            attr:aria-label=self.submit_label.clone() on:click=move|_|state.submit()>
            <CheckIcon attr:style="width:30%;height:30%"/>
        </ActionIcon>};
        let formatted = self.formatted;
        let time = if state.range {
            let range_info = Styles::default()
                .class(
                    "root",
                    class("rangeInfo", inline::RANGE_INFO, modal::RANGE_INFO),
                )
                .style("root", styles.css("rangeInfo", ""));
            view!{
                <Text styles=range_info attr:hidden=move||level.get()!=CalendarLevel::Month>{move||formatted.get()}</Text>
                <div style:display=move||(level.get()!=CalendarLevel::Month).then_some("none") class=class("rangeTimeWrapper",inline::RANGE_TIME_WRAPPER,modal::RANGE_TIME_WRAPPER) style=styles.css("rangeTimeWrapper","")>
                    {time_input(false)}{time_input(true)}{submit}
                </div>
            }.into_any()
        } else {
            view!{<div style:display=move||(level.get()!=CalendarLevel::Month).then_some("none") class=class("timeWrapper",inline::TIME_WRAPPER,modal::TIME_WRAPPER) style=styles.css("timeWrapper","")>
                {time_input(false)}{submit}
            </div>}.into_any()
        };
        view! {<div class=class("root","","") style=styles.css("root","")>
            {calendar}{time}
        </div>}
        .into_any()
    }
}

macro_rules! date_time_picker {
    ($name:ident,$inline:literal) => {
        #[component]
        pub fn $name(
            #[prop(optional, into)] kind: DatePickerType,
            #[prop(optional)] value: Option<RwSignal<DateTimeValue>>,
            #[prop(optional, into)] default_value: Option<DateTimeValue>,
            #[prop(optional)] on_change: Option<Callback<DateTimeValue>>,
            #[prop(optional)] on_submit: Option<Callback<()>>,
            #[prop(optional)] date: Option<RwSignal<CalendarDate>>,
            #[prop(optional)] default_date: Option<CalendarDate>,
            #[prop(optional)] level: Option<RwSignal<CalendarLevel>>,
            #[prop(optional, into)] default_level: CalendarLevel,
            #[prop(optional)] min_date: Option<CalendarDateTime>,
            #[prop(optional)] max_date: Option<CalendarDateTime>,
            #[prop(optional, into)] locale: Option<String>,
            #[prop(optional)] options: CalendarOptions,
            #[prop(optional)] full_width: Option<bool>,
            #[prop(optional)] number_of_columns: Option<usize>,
            #[prop(optional)] presets: Vec<DatePreset<CalendarDateTime>>,
            #[prop(optional, into)] value_format: String,
            #[prop(optional)] value_formatter: Option<Callback<CalendarDateTime, String>>,
            #[prop(optional, into)] label_separator: String,
            #[prop(optional)] allow_single_date_in_range: bool,
            #[prop(optional)] with_seconds: bool,
            #[prop(default = "24h")] time_format: &'static str,
            #[prop(optional, into)] default_time_value: String,
            #[prop(optional)] time_picker_props: SpinOptions,
            #[prop(optional)] end_time_picker_props: SpinOptions,
            #[prop(default="Submit".into(),into)] submit_label: String,
            #[prop(optional)] opened: Option<RwSignal<bool>>,
            #[prop(optional)] on_dropdown_close: Option<Callback<()>>,
            #[prop(optional)] clearable: bool,
            #[prop(default="Clear".into(),into)] clear_label: String,
            #[prop(default = "popover")] dropdown_type: &'static str,
            #[prop(default = "bottom-start")] position: &'static str,
            #[prop(optional, into)] placeholder: String,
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
            #[prop(optional, into)] left: Option<ViewFnOnce>,
            #[prop(optional, into)] right: Option<ViewFnOnce>,
            #[prop(optional)] styles: Styles,
        ) -> impl IntoView {
            let value = value.unwrap_or_else(|| {
                RwSignal::new(default_value.unwrap_or_else(|| DateTimeValue::empty(kind)))
            });
            let range = value.with_untracked(|v| v.kind() == DatePickerType::Range);
            let mut state = DateTimeState {
                value,
                changed: on_change,
                submit: on_submit,
                min: min_date,
                max: max_date,
                visibility: None,
                seconds: with_seconds,
                range,
            };
            let styles = styles.resolve(stringify!($name));
            let mut options = options;
            options.full_width = full_width.unwrap_or($inline);
            if let Some(n) = number_of_columns {
                options.number_of_columns = n;
            }
            if let Some(v) = locale {
                options.locale = v;
            }
            options.min_date = min_date.map(|v| v.date()).or(options.min_date);
            options.max_date = max_date.map(|v| v.date()).or(options.max_date);
            let settings = options.settings();
            let separator = if label_separator.is_empty() {
                settings.label_separator
            } else {
                label_separator
            };
            let pattern = if value_format.is_empty() {
                if with_seconds {
                    "DD/MM/YYYY HH:mm:ss".to_owned()
                } else {
                    "DD/MM/YYYY HH:mm".to_owned()
                }
            } else {
                value_format
            };
            let formatted = Signal::derive(move || {
                value.with(|v| {
                    let mut text = v.format(&separator, |d| {
                        if let Some(f) = value_formatter {
                            f.run(*d)
                        } else {
                            format_date_time(*d, &pattern, &settings.locale)
                        }
                    });
                    if matches!(v, DateTimeValue::Range(Some(_), None)) {
                        text.push_str("...");
                    }
                    text
                })
            });
            let with_presets = !presets.is_empty();
            let mut editor = Editor {
                state,
                formatted,
                options,
                size: size.clone(),
                styles: styles.clone(),
                name: stringify!($name),
                page: date,
                default_date,
                level,
                default_level,
                default_time_value,
                presets,
                allow_single: allow_single_date_in_range,
                time_picker_props,
                end_time_picker_props,
                time_format,
                submit_label,
            };
            if $inline {
                return editor.draw();
            }
            let field = Field {
                name: stringify!($name),
                id: id.unwrap_or_else(|| crate::theme::id("datetime")),
                size,
                radius,
                variant,
                label,
                description,
                error,
                success,
                disabled,
                required,
                styles,
            };
            let closed = Callback::new(move |_| {
                state.finish();
                if let Some(f) = on_dropdown_close {
                    f.run(());
                }
            });
            let visibility = Visibility::new(opened, &field, readonly, Some(closed));
            state.visibility = Some(visibility);
            editor.state = state;
            let hidden = Signal::derive(move || {
                value.with(|v| {
                    v.format("–", |d| to_date_time_string(*d))
                        .trim_end()
                        .to_owned()
                })
            });
            let input = PickerField {
                field,
                visibility,
                name,
                form,
                placeholder,
                hidden,
                formatted,
                clearable,
                clear_label,
                clear: Callback::new(move |_| state.clear()),
                with_presets,
                modal: dropdown_type == "modal",
                position,
                left,
                right,
            };
            input.render(std::sync::Arc::new(move || editor.draw()), None)
        }
    };
}
date_time_picker!(InlineDateTimePicker, true);
date_time_picker!(DateTimePicker, false);
