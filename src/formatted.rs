use crate::{
    Combobox, ComboboxDropdown, ComboboxOption, ComboboxOptions, ComboboxSearch, ComboboxStore,
    classes::{self as c, phone_input as phone},
    input::Field,
    theme::*,
};
use leptos::prelude::*;
use web_sys::HtmlInputElement;

#[derive(Clone, Debug, PartialEq)]
pub struct MaskedValue {
    pub raw: String,
    pub text: String,
    pub complete: bool,
}

#[derive(Clone)]
enum Slot {
    Literal(char),
    Token {
        accept: fn(char) -> bool,
        optional: bool,
    },
}

#[derive(Clone)]
pub struct InputMask {
    slots: Vec<Slot>,
}
impl InputMask {
    pub fn new(pattern: &str) -> Self {
        Self::with_tokens(pattern, &[])
    }
    pub fn with_tokens(pattern: &str, tokens: &[(char, fn(char) -> bool)]) -> Self {
        let mut slots = vec![];
        let mut optional = false;
        let mut chars = pattern.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                slots.push(Slot::Literal(chars.next().unwrap_or(ch)));
                continue;
            }
            if ch == '?' {
                optional = true;
                continue;
            }
            let matcher: Option<fn(char) -> bool> = tokens
                .iter()
                .find(|(k, _)| *k == ch)
                .map(|(_, f)| *f)
                .or(match ch {
                    '9' => Some(|c| c.is_ascii_digit()),
                    'a' => Some(|c| c.is_ascii_alphabetic()),
                    'A' => Some(|c| c.is_ascii_uppercase()),
                    '*' => Some(|c| c.is_ascii_alphanumeric()),
                    '#' => Some(|c| c.is_ascii_digit() || matches!(c, '+' | '-')),
                    _ => None,
                });
            slots.push(if let Some(accept) = matcher {
                Slot::Token { accept, optional }
            } else {
                Slot::Literal(ch)
            });
        }
        Self { slots }
    }
    pub fn apply(&self, input: &str, slot_char: Option<char>) -> MaskedValue {
        let mut text = String::new();
        let mut raw = String::new();
        let mut pending = String::new();
        let mut chars = input.chars().peekable();
        let mut complete = true;
        for slot in &self.slots {
            match slot {
                Slot::Literal(ch) => {
                    chars.next_if_eq(ch);
                    pending.push(*ch);
                }
                Slot::Token { accept, optional } => {
                    if let Some(ch) = chars.find(|&ch| accept(ch)) {
                        text.push_str(&pending);
                        pending.clear();
                        text.push(ch);
                        raw.push(ch);
                    } else {
                        if !optional {
                            complete = false;
                        }
                        if let Some(slot) = slot_char {
                            text.push_str(&pending);
                            pending.clear();
                            text.push(slot);
                        }
                    }
                }
            }
        }
        if complete || slot_char.is_some() {
            text.push_str(&pending);
        }
        MaskedValue {
            raw,
            text,
            complete,
        }
    }
}
impl From<&str> for InputMask {
    fn from(mask: &str) -> Self {
        Self::new(mask)
    }
}
impl From<String> for InputMask {
    fn from(mask: String) -> Self {
        Self::new(&mask)
    }
}

#[component]
pub fn MaskInput(
    #[prop(into)] mask: InputMask,
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] on_change_raw: Option<Callback<String>>,
    #[prop(optional)] on_complete: Option<Callback<String>>,
    #[prop(default = '_')] slot_char: char,
    #[prop(optional)] always_show_mask: bool,
    #[prop(optional)] show_mask_on_focus: bool,
    #[prop(optional)] auto_clear: bool,
    #[prop(optional)] transform: Option<Callback<String, String>>,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] required: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let field = Field {
        name: "MaskInput",
        id: id.unwrap_or_else(|| crate::theme::id("mask")),
        size,
        variant,
        radius,
        label,
        description,
        error,
        disabled,
        required,
        styles: styles.resolve("MaskInput"),
        ..Default::default()
    };
    let mask = StoredValue::new(mask);
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let focus = RwSignal::new(false);
    let apply =
        move |s: &str, hint: bool| mask.with_value(|mask| mask.apply(s, hint.then_some(slot_char)));
    let commit = move |v: MaskedValue| {
        let complete = v.complete && !v.raw.is_empty();
        value.set(v.text.clone());
        if let Some(f) = on_change {
            f.run(v.text.clone());
        }
        if let Some(f) = on_change_raw {
            f.run(v.raw);
        }
        if complete && let Some(f) = on_complete {
            f.run(v.text);
        }
    };
    let control = view! {<input id=field.id.clone() name=opt(name) class=field.class("input",c::input::INPUT)
    placeholder=opt(placeholder) disabled=move||disabled.get() required=required aria-describedby=field.described()
    data-error=move||flag(!error.with(String::is_empty)) data-variant=field.variant.clone()
    prop:value=move||apply(&value.get(),always_show_mask||show_mask_on_focus&&focus.get()).text
    on:focus=move|_|focus.set(true)
    on:blur=move|_|{
        focus.set(false);
        if auto_clear&&!apply(&value.get_untracked(),false).complete{commit(apply("",false));}
    }
    on:input=move|e|{
        let input=event_target::<HtmlInputElement>(&e);
        let raw=input.value();
        let start=input.selection_start().ok().flatten().unwrap_or_default() as usize;
        let before=String::from_utf16_lossy(&raw.encode_utf16().take(start).collect::<Vec<_>>());
        let prepare=|s:String|if let Some(f)=transform{f.run(s)}else{s};
        let next=apply(&prepare(raw),false);
        let visible=apply(&next.text,always_show_mask||show_mask_on_focus).text;
        let caret=apply(&prepare(before),false).text.encode_utf16().count() as u32;
        input.set_value(&visible);
        let _=input.set_selection_range(caret,caret);
        commit(next);
    }/>};
    field.wrap(control.into_any(), None, None, false, false)
}

#[component]
pub fn PinInput(
    #[prop(default = 4)] length: usize,
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] on_complete: Option<Callback<String>>,
    #[prop(optional)] numeric: bool,
    #[prop(optional)] mask: bool,
    #[prop(default = true)] one_time_code: bool,
    #[prop(default = true)] manage_focus: bool,
    #[prop(optional)] autofocus: bool,
    #[prop(default="PinInput".into(),into)] aria_label: String,
    #[prop(optional, into)] name: String,
    #[prop(default="○".into(),into)] placeholder: String,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="sm".into(),into)] gap: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional, into)] error: Signal<bool>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let prefix = id("pin");
    let refs = StoredValue::new(
        (0..length)
            .map(|_| NodeRef::<leptos::html::Input>::new())
            .collect::<Vec<_>>(),
    );
    let focus = move |index: usize| {
        if manage_focus {
            refs.with_value(|nodes| {
                if let Some(el) = nodes.get(index).and_then(|n| n.get_untracked()) {
                    let _ = el.focus();
                    el.select();
                }
            });
        }
    };
    let parse = move |input: &str| {
        input
            .chars()
            .filter(|c| {
                if numeric {
                    c.is_ascii_digit()
                } else {
                    c.is_ascii_alphanumeric()
                }
            })
            .take(length)
            .collect::<Vec<_>>()
    };
    let split = move |s: &str| {
        let mut slots: Vec<_> = parse(s).into_iter().map(Some).collect();
        slots.resize(length, None);
        slots
    };
    let slots = RwSignal::new(split(&value.get_untracked()));
    let sync = StoredValue::new(value.get_untracked());
    Effect::new(move |_| {
        let v = value.get();
        if v != sync.get_value() {
            slots.set(split(&v));
            sync.set_value(v);
        }
    });
    let update = move |index: usize, raw: String| {
        if readonly.get_untracked() || disabled.get_untracked() {
            return;
        }
        let digits = parse(&raw);
        if !raw.is_empty() && digits.is_empty() {
            if let Some(el) = refs.with_value(|v| v[index].get_untracked()) {
                el.set_value(
                    &slots.with_untracked(|v| v[index].map(|c| c.to_string()).unwrap_or_default()),
                );
            }
            return;
        }
        let start = if digits.len() >= length { 0 } else { index };
        slots.update(|slots| {
            if digits.is_empty() {
                slots[index] = None;
            } else {
                for (slot, &c) in slots[start..].iter_mut().zip(&digits) {
                    *slot = Some(c);
                }
            }
        });
        let text = slots.with_untracked(|v| v.iter().flatten().collect::<String>());
        sync.set_value(text.clone());
        value.set(text.clone());
        if !digits.is_empty() {
            focus((start + digits.len()).min(length.saturating_sub(1)));
        }
        if let Some(f) = on_change {
            f.run(text.clone());
        }
        if text.len() == length
            && let Some(f) = on_complete
        {
            f.run(text);
        }
    };
    let vars = format!(
        "--group-gap:{};--group-align:center;--group-justify:flex-start;--group-wrap:nowrap;--pin-input-size:{};",
        spacing(&gap),
        size_var("pin-input-size", &size)
    );
    let mut wrapper = format!(
        "--input-height:{};--input-fz:{};--input-padding:0;--input-text-align:center;",
        size_var("input-height", &size),
        font_size(&size)
    );
    set(&mut wrapper, "--input-radius", &crate::radius(&radius));
    let controls=(0..length).map(|i|{
        let field=refs.with_value(|refs|refs[i]);
        let off=move||flag(disabled.get());
        let invalid=move||flag(error.get());
        view!{<div class=styles.classes("pinInput",&join(&[c::pin_input::PIN_INPUT,c::input::WRAPPER])) style=styles.css("pinInput",&wrapper)
            data-size=size.clone() data-variant=variant.clone() data-disabled=off data-error=invalid>
            <input node_ref=field class=styles.classes("input",&join(&[c::input::INPUT,"mantine-PinInput-input"])) id=format!("{prefix}-{}",i+1)
                data-variant=variant.clone() placeholder=placeholder.clone() aria-label=aria_label.clone()
                type=if mask{"password"}else{"text"} inputmode=if numeric{"numeric"}else{"text"}
                autofocus=autofocus&&i==0 autocomplete=if one_time_code{"one-time-code"}else{"off"}
                disabled=move||disabled.get() readonly=move||readonly.get() aria-invalid=invalid data-error=invalid
                prop:value=move||slots.with(|v|v[i].map(|c|c.to_string()).unwrap_or_default())
                on:focus=move|_|if let Some(el)=field.get_untracked(){el.select();}
                on:input=move|e|update(i,event_target_value(&e))
                on:keydown=move|ev|match ev.key().as_str(){
                    "ArrowRight" if manage_focus=>{ev.prevent_default();focus(i+1);}
                    "ArrowLeft" if manage_focus&&i>0=>{ev.prevent_default();focus(i-1);}
                    "Backspace" if manage_focus&&i>0&&slots.with_untracked(|v|v[i].is_none())=>{
                        ev.prevent_default();update(i-1,String::new());focus(i-1);
                    }
                    _=>{}
                }/>
        </div>}
    }).collect_view();
    view! {
        <div id=prefix class=styles.classes("root",&join(&[c::pin_input::ROOT,c::group::ROOT])) style=styles.css("root",&vars)
            role="group" dir="ltr" data-size=size>{controls}</div>
        <input type="hidden" name=opt(name) value=move||value.get()/>
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Country {
    pub iso2: &'static str,
    pub name: &'static str,
    pub dial_code: &'static str,
    pub format: &'static str,
    pub area_codes: &'static [&'static str],
    pub priority: usize,
    pub national_prefix: &'static str,
}
#[rustfmt::skip]
#[path="countries.rs"]
mod countries;
pub use countries::COUNTRIES;

pub fn guess_country(number: &str, countries: &[Country]) -> Option<Country> {
    let digits = number
        .chars()
        .filter(char::is_ascii_digit)
        .collect::<String>();
    countries
        .iter()
        .filter(|c| digits.starts_with(c.dial_code))
        .max_by_key(|c| {
            let local = &digits[c.dial_code.len()..];
            let matched = c.area_codes.iter().any(|area| local.starts_with(area));
            (c.dial_code.len(), matched, std::cmp::Reverse(c.priority))
        })
        .copied()
}

impl Country {
    pub fn by_code(code: &str) -> Option<Self> {
        COUNTRIES
            .iter()
            .find(|c| c.iso2.eq_ignore_ascii_case(code))
            .copied()
    }
    pub fn format_number(self, national: &str, international: bool) -> String {
        let mut digits = national.chars().filter(char::is_ascii_digit).peekable();
        let mut out = if international {
            format!("+{} ", self.dial_code)
        } else {
            String::new()
        };
        for ch in self.format.chars() {
            if digits.peek().is_none() {
                break;
            }
            if ch == '.' {
                out.push(digits.next().unwrap());
            } else {
                out.push(ch);
            }
        }
        out
    }
    fn limit(self, number: &str) -> String {
        number
            .chars()
            .filter(char::is_ascii_digit)
            .take(self.format.matches('.').count())
            .collect()
    }
}

#[component]
pub fn PhoneInput(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional, into)] default_country: String,
    #[prop(optional)] only_countries: Vec<String>,
    #[prop(optional)] exclude_countries: Vec<String>,
    #[prop(optional)] preferred_countries: Vec<String>,
    #[prop(default = true)] searchable: bool,
    #[prop(default = true)] international: bool,
    #[prop(default = true)] detect_country: bool,
    #[prop(default = "international")] value_format: &'static str,
    #[prop(default="Search countries".into(),into)] search_placeholder: String,
    #[prop(optional)] on_country_change: Option<Callback<Country>>,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional)] required: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let mut countries = COUNTRIES
        .iter()
        .copied()
        .filter(|c| {
            (only_countries.is_empty()
                || only_countries
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(c.iso2)))
                && !exclude_countries
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(c.iso2))
        })
        .collect::<Vec<_>>();
    countries.sort_by_key(|c| {
        preferred_countries
            .iter()
            .position(|s| s.eq_ignore_ascii_case(c.iso2))
            .unwrap_or(usize::MAX)
    });
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let initial = value.get_untracked();
    let country = RwSignal::new(
        guess_country(initial.strip_prefix('+').unwrap_or(""), &countries).or_else(|| {
            countries
                .iter()
                .find(|c| c.iso2.eq_ignore_ascii_case(&default_country))
                .copied()
        }),
    );
    let countries = StoredValue::new(countries);
    let national = move |text: &str, c: Option<Country>| {
        let digits = text
            .chars()
            .filter(char::is_ascii_digit)
            .collect::<String>();
        if let Some(c) = c {
            let local = if text.starts_with('+') {
                digits.strip_prefix(c.dial_code).unwrap_or(&digits)
            } else {
                digits.strip_prefix(c.national_prefix).unwrap_or(&digits)
            };
            c.limit(local)
        } else {
            digits
        }
    };
    let display = move || {
        let c = country.get();
        let text = value.get();
        c.map_or_else(
            || text.clone(),
            |c| c.format_number(&national(&text, Some(c)), international),
        )
    };
    let commit = move |c: Option<Country>, local: String| {
        if c != country.get_untracked() {
            country.set(c);
            if let Some(c) = c
                && let Some(f) = on_country_change
            {
                f.run(c);
            }
        }
        let next = match c {
            Some(c) if value_format == "international" => format!("+{}{local}", c.dial_code),
            Some(c) if value_format == "formatted" => c.format_number(&local, international),
            _ => local,
        };
        value.set(next.clone());
        if let Some(f) = on_change {
            f.run(next);
        }
    };
    let input = NodeRef::<leptos::html::Input>::new();
    let store = ComboboxStore::new();
    let query = RwSignal::new(String::new());
    let submit = Callback::new(move |code: String| {
        if let Some(next) = Country::by_code(&code) {
            let local = national(&value.get_untracked(), country.get_untracked());
            commit(Some(next), next.limit(&local));
            store.close();
            query.set(String::new());
            if let Some(el) = input.get_untracked() {
                let _ = el.focus();
            }
        }
    });
    let list = move || {
        let term = query.get().trim().to_lowercase();
        countries.with_value(|all|all.iter().copied().filter(|c|
            c.name.to_lowercase().contains(&term)||c.iso2.contains(&term)||c.dial_code.starts_with(term.trim_start_matches('+')))
            .map(|c|view!{<ComboboxOption value=c.iso2 active=Signal::derive(move||country.get()==Some(c))>
                <span class=phone::COUNTRY_OPTION>
                    <span class=phone::OPTION_NAME>{c.name}</span>
                    <span class=phone::OPTION_DIAL_CODE>{format!("+{}",c.dial_code)}</span>
                </span>
            </ComboboxOption>}).collect_view())
    };
    let left = view! {<button type="button" class=join(&["mantine-focus-auto",phone::COUNTRY_BUTTON,c::unstyled_button::ROOT])
        disabled=move||disabled.get()||readonly.get() aria-haspopup="listbox" aria-controls=store.list_id()
        aria-expanded=move||store.opened.get().to_string() aria-label=move||country.get().map_or("Select country",|c|c.name)
        on:click=move|_|store.toggle() on:keydown=move|e|{store.handle_key(&e,false);}>
        <span class=phone::COUNTRY_BUTTON_CODE>{move||country.get().map_or_else(||"+".into(),|c|c.iso2.to_uppercase())}</span>
    </button>};
    let mut styles = styles.resolve("PhoneInput");
    let width = match size.as_str() {
        "md" => 48.,
        "lg" => 54.,
        "xl" => 60.,
        _ => 42.,
    };
    let wrapper = styles.styles.entry("wrapper".into()).or_default();
    set(wrapper, "--input-left-section-width", &rem(width));
    set(wrapper, "--input-left-section-pointer-events", "all");
    let field = Field {
        name: "PhoneInput",
        id: id.unwrap_or_else(|| crate::theme::id("phone")),
        label,
        description,
        error,
        size,
        required,
        variant,
        radius,
        disabled,
        styles,
        ..Default::default()
    };
    let control = view! {<input node_ref=input id=field.id.clone() class=field.class("input",c::input::INPUT) autocomplete="off" type="tel"
    prop:value=display placeholder=opt(placeholder) data-variant=field.variant.clone() data-error=move||flag(!error.with(String::is_empty))
    aria-describedby=field.described() disabled=move||disabled.get() readonly=move||readonly.get() required=required
    on:input=move|e|{
        let text=event_target_value(&e);
        let c=if detect_country&&text.starts_with('+'){countries.with_value(|all|guess_country(&text,all))}else{country.get_untracked()};
        commit(c,national(&text,c));
    }/>};
    store.set_target_id(format!("{}-wrapper", field.id));
    let field = field.wrap(
        control.into_any(),
        Some(left.into_any()),
        None,
        false,
        false,
    );
    let hidden =
        opt(name).map(|name| view! {<input type="hidden" name=name value=move||value.get()/>});
    view! {
        <Combobox store on_option_submit=submit>
            {field}
            <ComboboxDropdown>
                {searchable.then(||view!{<ComboboxSearch value=query placeholder=search_placeholder.clone()/>})}
                <ComboboxOptions aria_label="Countries">{list}</ComboboxOptions>
            </ComboboxDropdown>
        </Combobox>
        {hidden}
    }
}
