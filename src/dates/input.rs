use super::{calendar::*, values::*};
use crate::{
    InputClearButton, InputPlaceholder, Modal, classes as c, dom,
    floating::{FLOAT_CSS, Floating},
    input::{Field, RightSection},
    theme::*,
};
use leptos::prelude::*;

#[derive(Clone, Copy)]
pub(super) struct Visibility {
    pub open: RwSignal<bool>,
    pub disabled: Signal<bool>,
    pub readonly: Signal<bool>,
    pub closed: Option<Callback<()>>,
    pub keyboard: StoredValue<bool>,
    pub anchor: StoredValue<String>,
}
impl Visibility {
    pub fn new(
        opened: Option<RwSignal<bool>>,
        field: &Field,
        readonly: Signal<bool>,
        closed: Option<Callback<()>>,
    ) -> Self {
        let state = Self {
            open: opened.unwrap_or_else(|| RwSignal::new(false)),
            disabled: field.disabled,
            readonly,
            closed,
            keyboard: StoredValue::new(false),
            anchor: StoredValue::new(field.id.clone()),
        };
        Effect::new(move |previous: Option<bool>| {
            let open = state.open.get();
            let locked = state.disabled.get() || state.readonly.get();
            if open && locked {
                state.open.set(false);
            }
            if !open && previous == Some(true) {
                if let Some(f) = state.closed {
                    f.run(());
                }
                if state.keyboard.get_value() {
                    state.focus();
                }
            }
            open
        });
        state
    }
    fn focus(self) {
        if let Some(el) = document().get_element_by_id(&self.anchor.get_value()) {
            dom::focus(&el);
        }
    }
    fn show(self) {
        if !self.disabled.get_untracked()
            && !self.readonly.get_untracked()
            && !self.open.get_untracked()
        {
            self.keyboard.set_value(false);
            self.open.set(true);
        }
    }
    pub fn close(self) {
        self.open.set(false);
    }
}

pub(super) struct PickerField {
    pub field: Field,
    pub visibility: Visibility,
    pub name: String,
    pub form: String,
    pub placeholder: String,
    pub hidden: Signal<String>,
    pub formatted: Signal<String>,
    pub clearable: bool,
    pub clear_label: String,
    pub clear: Callback<()>,
    pub with_presets: bool,
    pub modal: bool,
    pub position: &'static str,
    pub left: Option<ViewFnOnce>,
    pub right: Option<ViewFnOnce>,
}
impl PickerField {
    fn section(&self) -> RightSection {
        let clear_label = self.clear_label.clone();
        let visibility = self.visibility;
        let clear = self.clear;
        let clearable = self.clearable;
        let hidden = self.hidden;
        let size = self.field.size.clone();
        RightSection::when(
            move || {
                clearable
                    && !visibility.disabled.get()
                    && !visibility.readonly.get()
                    && !hidden.with(String::is_empty)
            },
            move || {
                view! {
                    <InputClearButton size=size.clone() aria_label=clear_label.clone() on_clear=Callback::new(move|_|{
                        clear.run(());visibility.focus();
                    })/>
                }
            },
        )
    }
    pub fn render(mut self, children: ChildrenFn, editable: Option<Editable>) -> AnyView {
        let visibility = self.visibility;
        let clear = if let Some(right) = self.right.take() {
            RightSection::Static(Some(right.run()))
        } else {
            self.section()
        };
        let field = &self.field;
        let open = visibility.open;
        let disabled = visibility.disabled;
        let readonly = visibility.readonly;
        let error = field.error;
        let text = self.formatted;
        let name = opt(self.name);
        let form = opt(self.form);
        let hidden = self.hidden;
        let label = opt(field.label.clone()).unwrap_or_else(|| "Select date".into());
        let popover_id = id("dates-dropdown");
        let button_mode = editable.is_none();
        let control = if let Some(edit) = editable {
            let raw = RwSignal::new(text.get_untracked());
            let typing = StoredValue::new(false);
            Effect::new(move |_| {
                let s = text.get();
                if !typing.get_value() {
                    raw.set(s);
                }
            });
            let input = move |e| {
                let value = event_target_value(&e);
                typing.set_value(true);
                raw.set(value.clone());
                visibility.show();
                if value.trim().is_empty() && edit.allow_empty {
                    edit.change.run(None);
                } else if let Some(day) = edit.parse.run(value) {
                    edit.change.run(Some(day));
                }
            };
            let blur = move |_: web_sys::FocusEvent| {
                typing.set_value(false);
                visibility.close();
                if edit.fix_on_blur {
                    raw.set(text.get_untracked());
                }
            };
            let select = edit.selected;
            Effect::new(move |_| {
                select.track();
                if select.get_untracked() > 0 {
                    typing.set_value(false);
                    raw.set(text.get_untracked());
                }
            });
            view!{<input id=field.id.clone() class=field.class("input",c::input::INPUT)
                data-variant=field.variant.clone() data-dates-input="true"
                aria-describedby=field.described() aria-haspopup="dialog" aria-expanded=move||open.get().to_string() aria-controls=popover_id.clone()
                aria-invalid=move||flag(!error.with(String::is_empty)) data-error=move||flag(!error.with(String::is_empty))
                readonly=move||readonly.get() disabled=move||disabled.get() placeholder=opt(self.placeholder) required=field.required
                autocomplete="off" style=field.styles.css("input","") prop:value=move||raw.get()
                on:input=input on:blur=blur on:focus=move|_|visibility.show() on:click=move|_|visibility.show()
                on:keydown=move|e|match e.key().as_str(){
                    "Escape"=>visibility.close(),"ArrowDown"=>{e.prevent_default();visibility.show();}
                    "Enter" if open.get_untracked()=>{e.prevent_default();typing.set_value(false);raw.set(text.get_untracked());visibility.close();}
                    _=>{}
                }/>}.into_any()
        } else {
            let placeholder = self.placeholder;
            let content = move || {
                if text.with(String::is_empty) {
                    let label = placeholder.clone();
                    view! {<InputPlaceholder>{label}</InputPlaceholder>}.into_any()
                } else {
                    text.get().into_any()
                }
            };
            view!{<button type="button" id=field.id.clone() class=field.class("input",&join(&[c::input::INPUT,c::picker_input_base::INPUT]))
                style=field.styles.css("input","") data-variant=field.variant.clone() data-dates-input="true"
                data-read-only=move||flag(readonly.get()) disabled=move||disabled.get() aria-disabled=move||flag(readonly.get())
                aria-describedby=field.described() aria-haspopup="dialog" aria-expanded=move||open.get().to_string() aria-controls=popover_id.clone()
                aria-required=flag(field.required) data-error=move||flag(!error.with(String::is_empty))
                on:click=move|e|if open.get_untracked(){visibility.close();}else{visibility.show();visibility.keyboard.set_value(e.detail()==0);}
                on:keydown=move|e|if e.key()=="ArrowDown"{e.prevent_default();visibility.show();visibility.keyboard.set_value(true);}>
                {content}
            </button>}.into_any()
        };
        let input = field.wrap(
            control,
            self.left.map(ViewFnOnce::run),
            clear,
            button_mode,
            button_mode,
        );
        let with_presets = self.with_presets;
        let panel = if self.modal {
            (move||open.get().then(||{
                let panel_id=popover_id.clone();
                let content=children();
                view!{<Modal opened=open on_close=Callback::new(move|_|visibility.close()) with_close_button=false aria_label=label.clone() size="auto"
                    attr:data-dates-modal="true">
                    <div id=panel_id data-dates-dropdown="true" on:keydown=move|_|visibility.keyboard.set_value(true)>
                        {content}
                    </div>
                </Modal>}
            })).into_any()
        } else {
            let node = NodeRef::new();
            let mut config = Floating::at(format!("{}-wrapper", field.id), self.position);
            config.width = String::new();
            config.max_height = f64::INFINITY;
            config.trap_focus = button_mode;
            config.return_focus = button_mode;
            config.attach(
                node,
                open.into(),
                Callback::new(move |_| visibility.close()),
            );
            let extra = if button_mode {
                c::picker_input_base::DROPDOWN
            } else {
                c::date_input::DROPDOWN
            };
            let class = field
                .styles
                .classes("dropdown", &join(&[c::popover::DROPDOWN, extra]));
            let style = field.styles.css("dropdown", FLOAT_CSS);
            (move||open.get().then(||view!{
                <div node_ref=node id=popover_id.clone() popover="manual" role="dialog" aria-label=label.clone()
                    class=class.clone() style=style.clone() data-dates-dropdown="true" data-with-presets=flag(with_presets)
                    on:keydown=move|_|visibility.keyboard.set_value(true) on:pointerdown=move|_|visibility.keyboard.set_value(false)
                    on:mousedown=move|e|if !button_mode{e.prevent_default();}>{children()}</div>
            })).into_any()
        };
        view!{{input}{panel}<input type="hidden" name=name form=form value=move||hidden.get() disabled=move||disabled.get()/>}.into_any()
    }
}
#[derive(Clone, Copy)]
pub(super) struct Editable {
    allow_empty: bool,
    fix_on_blur: bool,
    parse: Callback<String, Option<CalendarDate>>,
    change: Callback<Option<CalendarDate>>,
    selected: RwSignal<u32>,
}

#[component]
pub fn PickerInputBase(
    #[prop(into)] formatted_value: Signal<String>,
    #[prop(optional, into)] hidden_value: Option<Signal<String>>,
    #[prop(optional)] opened: Option<RwSignal<bool>>,
    #[prop(optional)] on_dropdown_close: Option<Callback<()>>,
    #[prop(optional)] on_clear: Option<Callback<()>>,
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
    children: ChildrenFn,
) -> impl IntoView {
    let field = Field {
        name: "PickerInputBase",
        id: id.unwrap_or_else(|| crate::theme::id("dates")),
        size,
        radius,
        variant,
        label,
        description,
        error,
        success,
        disabled,
        required,
        styles: styles.resolve("PickerInputBase"),
    };
    let visibility = Visibility::new(opened, &field, readonly, on_dropdown_close);
    PickerField {
        field,
        visibility,
        name,
        form,
        placeholder,
        hidden: hidden_value.unwrap_or(formatted_value),
        formatted: formatted_value,
        clearable,
        clear_label,
        clear: Callback::new(move |_| {
            if let Some(f) = on_clear {
                f.run(());
            }
        }),
        with_presets: false,
        modal: dropdown_type == "modal",
        position,
        left,
        right,
    }
    .render(children, None)
}

struct InputPicker {
    options: CalendarOptions,
    unit: DateUnit,
    selection: Selection,
    presets: Vec<DatePreset>,
    name: &'static str,
    date: Option<RwSignal<CalendarDate>>,
    default_date: Option<CalendarDate>,
    level: Option<RwSignal<CalendarLevel>>,
    default_level: CalendarLevel,
    sort: bool,
    close: bool,
    editable: bool,
    fix: bool,
    custom_parser: Option<Callback<String, Option<CalendarDate>>>,
    formatter: Option<Callback<DateValue, String>>,
    pattern: String,
    separator: String,
    time: Option<RwSignal<ClockTime>>,
    on_date_time_change: Option<Callback<Option<CalendarDateTime>>>,
}
impl InputPicker {
    fn draw(self, mut input: PickerField) -> AnyView {
        let Self {
            mut options,
            unit,
            mut selection,
            presets,
            name,
            date,
            default_date,
            level,
            default_level,
            sort,
            close,
            editable,
            fix,
            custom_parser,
            formatter,
            pattern,
            separator,
            time,
            on_date_time_change,
        } = self;
        let value = selection.value;
        let visible = input.visibility;
        let mut settings = options.settings();
        if !separator.is_empty() {
            settings.label_separator = separator;
        }
        let locale = settings.locale.clone();
        let format = pattern.clone();
        input.hidden = Signal::derive(move || {
            value.with(|v| {
                v.format("–", |d| {
                    if let Some(t) = time {
                        to_date_time_string(d.and_time(t.get()))
                    } else {
                        to_date_string(*d)
                    }
                })
                .trim_end()
                .to_owned()
            })
        });
        input.formatted = Signal::derive(move || {
            value.with(|v| {
                if let Some(f) = formatter {
                    f.run(v.clone())
                } else if unit == DateUnit::Week {
                    get_week_formatter(v, &format, &settings)
                } else if let Some(t) = time {
                    v.format(&settings.label_separator, |d| {
                        format_date_time(d.and_time(t.get()), &format, &settings.locale)
                    })
                } else {
                    get_formatted_date(v, &format, &settings)
                }
            })
        });
        let (min, max) = (options.min_date, options.max_date);
        let page = date.unwrap_or_else(|| {
            RwSignal::new(
                value
                    .with_untracked(|v| v.first().copied())
                    .or(default_date)
                    .unwrap_or_else(|| get_default_clamped_date(min, max)),
            )
        });
        let level = level.unwrap_or_else(|| RwSignal::new(default_level));
        let selected = RwSignal::new(0);
        let on_change = selection.on_change;
        let changed = move |v: DateValue| {
            if let Some(f) = on_date_time_change {
                f.run(
                    v.first()
                        .map(|d| d.and_time(time.map(|t| t.get_untracked()).unwrap_or_default())),
                );
            }
            if let Some(f) = on_change {
                f.run(v);
            }
        };
        let clear = Callback::new(move |_| {
            let empty = DateValue::empty(value.with_untracked(DatesValue::kind));
            value.set(empty.clone());
            selected.update(|x| *x += 1);
            changed(empty);
        });
        input.clear = clear;
        let edit = editable.then(|| Editable {
            allow_empty: selection.allow_deselect,
            fix_on_blur: fix,
            selected,
            parse: Callback::new(move |s: String| {
                let parsed = if let Some(f) = custom_parser {
                    f.run(s).map(|d| d.and_time(ClockTime::MIN))
                } else {
                    parse_date_time(&s, &pattern, &locale)
                };
                parsed
                    .filter(|d| {
                        min.is_none_or(|m| d.date() >= m) && max.is_none_or(|m| d.date() <= m)
                    })
                    .map(|d| {
                        if let Some(t) = time {
                            t.set(d.time());
                        }
                        d.date()
                    })
            }),
            change: Callback::new(move |date: Option<CalendarDate>| {
                if let Some(d) = date {
                    page.set(d);
                }
                let v = DateValue::Single(date);
                value.set(v.clone());
                changed(v);
            }),
        });
        selection.on_change = Some(Callback::new(move |mut v: DateValue| {
            if sort && let DateValue::Multiple(days) = &mut v {
                days.sort();
                value.set(v.clone());
            }
            selected.update(|n| *n += 1);
            if close && matches!(v, DateValue::Single(_) | DateValue::Range(Some(_), Some(_))) {
                visible.close();
            }
            changed(v);
        }));
        options.prevent_focus = editable;
        let styles = input.field.styles.clone();
        let size = input.field.size.clone();
        let with_presets = !presets.is_empty();
        input.with_presets = with_presets;
        let children: ChildrenFn = std::sync::Arc::new(move || {
            if date.is_none() {
                page.set(
                    value
                        .with_untracked(|v| v.first().copied())
                        .or(default_date)
                        .unwrap_or_else(|| get_default_clamped_date(min, max)),
                );
            }
            CalendarModel::new(
                options.clone(),
                size.clone(),
                styles.clone(),
                name,
                ViewMode::Calendar,
                page,
                level,
                selection,
            )
            .render(presets.clone())
        });
        input.render(children, edit)
    }
}
macro_rules! picker_input {
    ($name:ident,$unit:ident,$pattern:literal,$edit:literal) => {
        #[component]
        pub fn $name(
            #[prop(optional, into)] kind: DatePickerType,
            #[prop(optional)] value: Option<RwSignal<DateValue>>,
            #[prop(optional, into)] default_value: Option<DateValue>,
            #[prop(optional)] on_change: Option<Callback<DateValue>>,
            #[prop(optional)] date: Option<RwSignal<CalendarDate>>,
            #[prop(optional)] default_date: Option<CalendarDate>,
            #[prop(optional)] level: Option<RwSignal<CalendarLevel>>,
            #[prop(optional, into)] default_level: Option<CalendarLevel>,
            #[prop(optional)] min_date: Option<CalendarDate>,
            #[prop(optional)] max_date: Option<CalendarDate>,
            #[prop(optional, into)] locale: Option<String>,
            #[prop(optional)] first_day_of_week: Option<u32>,
            #[prop(optional)] number_of_columns: Option<usize>,
            #[prop(optional)] exclude_date: Option<Callback<CalendarDate, bool>>,
            #[prop(optional)] options: CalendarOptions,
            #[prop(optional)] presets: Vec<DatePreset>,
            #[prop(default=$pattern.into(),into)] value_format: String,
            #[prop(optional)] value_formatter: Option<Callback<DateValue, String>>,
            #[prop(optional, into)] label_separator: String,
            #[prop(optional)] date_parser: Option<Callback<String, Option<CalendarDate>>>,
            #[prop(optional)] with_time: bool,
            #[prop(optional)] time: Option<RwSignal<ClockTime>>,
            #[prop(optional)] default_time: ClockTime,
            #[prop(optional)] on_date_time_change: Option<Callback<Option<CalendarDateTime>>>,
            #[prop(default = true)] fix_on_blur: bool,
            #[prop(default = true)] close_on_change: bool,
            #[prop(default = true)] sort_dates: bool,
            #[prop(optional)] allow_deselect: Option<bool>,
            #[prop(optional)] allow_single_date_in_range: bool,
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
            let mut options = options;
            if let Some(l) = locale {
                options.locale = l;
            }
            if let Some(n) = number_of_columns {
                options.number_of_columns = n;
            }
            options.first_day_of_week = first_day_of_week.or(options.first_day_of_week);
            options.min_date = min_date.or(options.min_date);
            options.max_date = max_date.or(options.max_date);
            options.exclude_date = exclude_date.or(options.exclude_date);
            let field = Field {
                name: stringify!($name),
                id: id.unwrap_or_else(|| crate::theme::id("dates")),
                size,
                radius,
                variant,
                label,
                description,
                error,
                success,
                disabled,
                required,
                styles: styles.resolve(stringify!($name)),
            };
            let unit = DateUnit::$unit;
            let mut selection = Selection::new(value, default_value, kind, unit);
            selection.on_change = on_change;
            selection.allow_deselect = allow_deselect.unwrap_or($edit && clearable);
            selection.allow_single = allow_single_date_in_range;
            let closed = Callback::new(move |_| {
                if selection
                    .value
                    .with_untracked(|v| matches!(v, DateValue::Range(Some(_), None)))
                {
                    selection.set(DateValue::Range(None, None));
                }
                if let Some(f) = on_dropdown_close {
                    f.run(());
                }
            });
            let visibility = Visibility::new(opened, &field, readonly, Some(closed));
            let input = PickerField {
                field,
                visibility,
                name,
                form,
                placeholder,
                hidden: Signal::default(),
                formatted: Signal::default(),
                clearable,
                clear_label,
                clear: Callback::new(|_| {}),
                with_presets: false,
                modal: dropdown_type == "modal",
                position,
                left,
                right,
            };
            InputPicker {
                options,
                unit,
                selection,
                presets,
                name: stringify!($name),
                date,
                default_date,
                level,
                default_level: default_level.unwrap_or_else(|| minimum_level(unit)),
                sort: sort_dates,
                close: close_on_change,
                editable: $edit,
                fix: fix_on_blur,
                custom_parser: date_parser,
                formatter: value_formatter,
                pattern: value_format,
                separator: label_separator,
                time: time.or_else(|| with_time.then(|| RwSignal::new(default_time))),
                on_date_time_change,
            }
            .draw(input)
        }
    };
}
picker_input!(DatePickerInput, Day, "MMMM D, YYYY", false);
picker_input!(WeekPickerInput, Week, "MMM D, YYYY", false);
picker_input!(MonthPickerInput, Month, "MMMM YYYY", false);
picker_input!(QuarterPickerInput, Quarter, "[Q]Q YYYY", false);
picker_input!(YearPickerInput, Year, "YYYY", false);
picker_input!(DateInput, Day, "MMMM D, YYYY", true);
