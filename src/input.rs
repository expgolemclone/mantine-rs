use crate::{
    ActionIcon, CloseButton,
    classes::{input as css, password_input as password},
    theme::*,
};
use leptos::prelude::*;
use web_sys::KeyboardEvent;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub label: String,
    pub value: String,
    pub disabled: bool,
    pub group: Option<String>,
}
impl Choice {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            group: None,
        }
    }
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }
}
impl From<&str> for Choice {
    fn from(s: &str) -> Self {
        Self::new(s, s)
    }
}
impl From<String> for Choice {
    fn from(s: String) -> Self {
        Self::new(s.clone(), s)
    }
}

pub fn choices<S: Into<Choice>>(items: impl IntoIterator<Item = S>) -> Vec<Choice> {
    items.into_iter().map(Into::into).collect()
}

#[derive(Clone)]
pub(crate) struct Field {
    pub name: &'static str,
    pub id: String,
    pub size: String,
    pub variant: String,
    pub radius: String,
    pub label: String,
    pub description: String,
    pub error: Signal<String>,
    pub success: Signal<String>,
    pub required: bool,
    pub disabled: Signal<bool>,
    pub styles: Styles,
}

impl Default for Field {
    fn default() -> Self {
        Self {
            name: "Input",
            id: id("input"),
            size: "sm".into(),
            variant: "default".into(),
            radius: String::new(),
            label: String::new(),
            description: String::new(),
            error: Signal::default(),
            success: Signal::default(),
            required: false,
            disabled: Signal::default(),
            styles: Styles::default(),
        }
    }
}

pub(crate) enum RightSection {
    Static(Option<AnyView>),
    Dynamic(Signal<bool>, ViewFn),
}
impl From<Option<AnyView>> for RightSection {
    fn from(view: Option<AnyView>) -> Self {
        Self::Static(view)
    }
}
impl RightSection {
    pub(crate) fn when(
        visible: impl Fn() -> bool + Send + Sync + 'static,
        render: impl Into<ViewFn>,
    ) -> Self {
        Self::Dynamic(Signal::derive(visible), render.into())
    }
}

pub(crate) fn message_style(styles: &Styles, part: &str, size: &str) -> String {
    let mut vars = String::new();
    if !size.is_empty() {
        set(
            &mut vars,
            &format!("--input-{part}-size"),
            &format!("calc({} - {})", font_size(size), rem(2.)),
        );
    }
    styles.css(part, &vars)
}

impl Field {
    pub fn class(&self, part: &str, base: &str) -> String {
        let static_class = if matches!(self.name, "Input" | "InputWrapper") {
            String::new()
        } else {
            format!("mantine-{}-{part}", self.name)
        };
        self.styles.classes(part, &join(&[base, &static_class]))
    }
    pub fn described(&self) -> impl Fn() -> Option<String> + Send + Sync + 'static {
        let id = self.id.clone();
        let error = self.error;
        let success = self.success;
        let description = !self.description.is_empty();
        move || {
            let mut ids = Vec::new();
            if !error.with(String::is_empty) {
                ids.push(format!("{id}-error"));
            } else if !success.with(String::is_empty) {
                ids.push(format!("{id}-success"));
            }
            if description {
                ids.push(format!("{id}-description"));
            }
            opt(ids.join(" "))
        }
    }
    pub fn label_wrap(&self, content: AnyView) -> AnyView {
        if self.name == "Input" {
            return content;
        }
        let error = self.error;
        let success = self.success;
        let required = self.required;
        let size = self.size.clone();
        let label = self.label.clone();
        let desc = self.description.clone();
        let id = &self.id;
        let fz = font_size(&size);
        let mut root_vars = String::new();
        let extra = if self.name == "PasswordInput" {
            set(
                &mut root_vars,
                "--psi-icon-size",
                &size_var("psi-icon-size", &size),
            );
            set(
                &mut root_vars,
                "--psi-button-size",
                &size_var("psi-button-size", &size),
            );
            password::ROOT
        } else {
            ""
        };
        let msg = |part: &'static str, base: &'static str, signal: Signal<String>| {
            let mid = format!("{id}-{part}");
            let style = message_style(&self.styles, part, &size);
            let class = self.class(part, base);
            let size = size.clone();
            move || {
                let msg = signal.get();
                (!msg.is_empty() && (part!="success" || error.with(String::is_empty))).then(||view!{
                    <p id=mid.clone() class=class.clone() style=style.clone() data-size=size.clone()>{msg}</p>
                })
            }
        };
        let error_text = msg("error", css::ERROR, error);
        let success_text = msg("success", css::SUCCESS, success);
        view!{
            <div class=join(&[extra,&self.class("root",css::ROOT)]) data-size=size.clone()
                style=self.styles.css("root",&root_vars) data-error=move||flag(!error.with(String::is_empty))
                data-variant=(self.variant!="default").then(||self.variant.clone())>
                {(!label.is_empty()).then(||view!{
                    <label for=id.clone() id=format!("{id}-label") class=self.class("label",css::LABEL)
                        style=self.styles.css("label",&format!("--input-label-size:{fz}")) data-size=size.clone() data-required=flag(required)>
                        {label}
                        {required.then(||view!{<span class=self.class("required",css::REQUIRED) aria-hidden="true">" *"</span>})}
                    </label>
                })}
                {(!desc.is_empty()).then(||view!{
                    <p class=self.class("description",css::DESCRIPTION) id=format!("{id}-description")
                        style=message_style(&self.styles,"description",&size) data-size=size.clone()>{desc}</p>
                })}
                {content}
                {error_text}
                {success_text}
            </div>
        }.into_any()
    }
    pub fn wrap(
        &self,
        content: AnyView,
        left: Option<AnyView>,
        right: impl Into<RightSection>,
        multiline: bool,
        pointer: bool,
    ) -> AnyView {
        let error = self.error;
        let success = self.success;
        let disabled = self.disabled;
        let top = !self.description.is_empty();
        let mut vars = String::new();
        if top {
            set(
                &mut vars,
                "--input-margin-top",
                "calc(var(--mantine-spacing-xs) / 2)",
            );
        }
        set(
            &mut vars,
            "--input-height",
            &size_var("input-height", &self.size),
        );
        set(&mut vars, "--input-fz", &font_size(&self.size));
        set(&mut vars, "--input-radius", &crate::radius(&self.radius));
        // Button inputs use multiline layout, but not the text editor's vertical padding.
        let button = matches!(
            self.name,
            "FileInput" | "PickerInputBase" | "DateTimePicker"
        ) || self.name.ends_with("PickerInput");
        if multiline && !button {
            set(
                &mut vars,
                "--input-padding-y",
                &size_var("input-padding-y", &self.size),
            );
        }
        if self.name == "Input" {
            set(&mut vars, "--input-left-section-pointer-events", "none");
        }
        if matches!(self.name, "Input" | "NativeSelect") {
            set(&mut vars, "--input-right-section-pointer-events", "none");
        }
        let left_on = flag(left.is_some());
        let class = self.class("section", css::SECTION);
        let style = self.styles.css("section", "");
        let wrap = move |pos: &'static str, child: AnyView| view! {<div class=class.clone() style=style.clone() data-position=pos>{child}</div>};
        let left = left.map(|v| wrap("left", v));
        let (right_on, right): (Signal<bool>, AnyView) = match right.into() {
            RightSection::Static(v) => (v.is_some().into(), v.map(|v| wrap("right", v)).into_any()),
            RightSection::Dynamic(visible, render) => (
                visible,
                (move || visible.get().then(|| wrap("right", render.run()))).into_any(),
            ),
        };
        self.label_wrap(view!{
            <div class=self.class("wrapper",css::WRAPPER) id=format!("{}-wrapper",self.id) data-variant=self.variant.clone() data-size=self.size.clone()
                style=self.styles.css("wrapper",&vars)
                style:--input-margin-bottom=move||(!error.with(String::is_empty)||!success.with(String::is_empty)).then_some("calc(var(--mantine-spacing-xs) / 2)")
                data-multiline=flag(multiline) data-pointer=flag(pointer)
                data-disabled=move||flag(disabled.get()) data-error=move||flag(!error.with(String::is_empty))
                data-success=move||flag(error.with(String::is_empty)&&!success.with(String::is_empty))
                data-with-left-section=left_on data-with-right-section=move||flag(right_on.get())>
                {left}{content}{right}
            </div>
        }.into_any())
    }
}

#[component]
pub fn InputWrapper(
    #[prop(into)] id: String,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(optional, into)] success: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(optional)] required: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    Field {
        name: "InputWrapper",
        id,
        label,
        description,
        error,
        success,
        size,
        required,
        styles,
        ..Field::default()
    }
    .label_wrap(children())
}

#[component]
pub fn InputBase(
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(optional, into)] success: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] left_section: Option<ViewFnOnce>,
    #[prop(optional, into)] right_section: Option<ViewFnOnce>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let field = Field {
        name: "InputBase",
        id: id.unwrap_or_else(|| crate::theme::id("input")),
        label,
        description,
        error,
        success,
        size,
        variant,
        radius,
        disabled,
        required,
        styles: styles.resolve("InputBase"),
    };
    let input = view! {<div id=field.id.clone() class=field.class("input",css::INPUT)
    style=field.styles.css("input","") data-variant=field.variant.clone() data-disabled=move||flag(disabled.get())
    data-error=move||flag(!error.with(String::is_empty))>{children()}</div>};
    field.wrap(
        input.into_any(),
        left_section.map(ViewFnOnce::run),
        right_section.map(ViewFnOnce::run),
        false,
        false,
    )
}

struct InputControl {
    field: Field,
    value: RwSignal<String>,
    placeholder: String,
    name: String,
    input_type: String,
    aria_label: String,
    autocomplete: String,
    autofocus: bool,
    max_length: Option<usize>,
    readonly: Signal<bool>,
    node_ref: NodeRef<leptos::html::Input>,
    on_input: Option<Callback<String>>,
    on_keydown: Option<Callback<KeyboardEvent>>,
    left: Option<ViewFnOnce>,
    right: Option<ViewFnOnce>,
    clear_label: String,
}

impl InputControl {
    fn draw(self) -> AnyView {
        let Self {
            field,
            value,
            placeholder,
            name,
            input_type,
            aria_label,
            autocomplete,
            autofocus,
            max_length,
            readonly,
            node_ref,
            on_input,
            on_keydown,
            left,
            right,
            clear_label,
        } = self;
        let password = field.name == "PasswordInput";
        let visible = RwSignal::new(false);
        let error = field.error;
        let success = field.success;
        let disabled = field.disabled;
        let required = field.required;
        let has_error = move || flag(!error.with(String::is_empty));
        let has_success =
            move || flag(error.with(String::is_empty) && !success.with(String::is_empty));
        let input_class = if password {
            field.styles.classes("innerInput", password::INNER_INPUT)
        } else {
            field.class("input", css::INPUT)
        };
        let change = move |text: String| {
            if let Some(f) = on_input {
                f.run(text.clone());
            }
            if !value.is_disposed() && value.with_untracked(|v| *v != text) {
                value.set(text);
            }
        };
        let autocomplete = if password && autocomplete.is_empty() {
            "off".to_owned()
        } else {
            autocomplete
        };
        let variant = (!password).then(|| field.variant.clone());
        let part = if password { "innerInput" } else { "input" };
        let input = view! {
            <input node_ref=node_ref id=field.id.clone() aria-label=opt(aria_label) class=input_class
                style=field.styles.css(part,"") name=opt(name) autocomplete=opt(autocomplete)
                type=move||if password && visible.get(){"text".to_owned()}else{input_type.clone()}
                required=required readonly=move||readonly.get() autofocus=autofocus maxlength=max_length
                placeholder=opt(placeholder) disabled=move||disabled.get() data-disabled=move||flag(disabled.get())
                aria-invalid=has_error aria-describedby=field.described() data-error=has_error data-success=has_success data-variant=variant
                data-invalid=move||flag(password&&!error.with(String::is_empty)) data-with-left-section=flag(password&&left.is_some())
                prop:value=move||value.get()
                on:input=move|e|change(event_target_value(&e))
                on:keydown=move|e|if let Some(f)=on_keydown{f.run(e)}/>
        };
        let control = if password {
            view!{
            <div class=field.class("input",&join(&[password::INPUT,css::INPUT])) style=field.styles.css("input","")
                data-error=has_error data-variant=field.variant.clone() data-disabled=move||flag(disabled.get())>{input}</div>
        }.into_any()
        } else {
            input.into_any()
        };
        let end = if password && right.is_none() {
            const EYE_BOUNDS: &str = "M0 0h256v256H0z";
            let toggle_visibility = move || {
                if !disabled.get_untracked() {
                    visible.update(|v| *v = !*v);
                }
            };
            let toggle = Styles::default()
                .class(
                    "root",
                    field
                        .styles
                        .classes("visibilityToggle", password::VISIBILITY_TOGGLE),
                )
                .style("root", field.styles.css("visibilityToggle", ""));
            RightSection::Static(Some(view!{
                <ActionIcon variant="subtle" color="gray" disabled=disabled radius=field.radius.clone() styles=toggle
                    attr:tabindex="-1" attr:aria-pressed=move||visible.get().to_string()
                    attr:aria-label="Toggle password visibility"
                    on:mousedown=move|e|{e.prevent_default();toggle_visibility();}
                    on:touchend=move|e|{e.prevent_default();toggle_visibility();}
                    on:keydown=move|e|if matches!(e.key().as_str()," "|"Enter"){
                        e.prevent_default();
                        toggle_visibility();
                    }>
                    <svg viewBox="0 0 256 256" style="width:var(--psi-icon-size);height:var(--psi-icon-size)" aria-hidden="true"
                        stroke="currentColor" stroke-width="16" stroke-linecap="round" stroke-linejoin="round">
                        <path d=EYE_BOUNDS stroke="none" fill="none"/>
                        {move||if visible.get() {
                            view!{
                                <path fill="none" d="M48 40l160 176M154.91 157.6a40 40 0 01-53.82-59.2M135.53 88.71a40 40 0 0132.3 35.53"/>
                                <path fill="none" d="M208.61 169.1C230.41 149.58 240 128 240 128s-32-72-112-72a126 126 0 00-20.68 1.68M74 68.6C33.23 89.24 16 128 16 128s32 72 112 72a118.05 118.05 0 0054-12.6"/>
                            }.into_any()
                        } else {
                            view!{
                                <path fill="none" d="M128 56c-80 0-112 72-112 72s32 72 112 72 112-72 112-72-32-72-112-72z"/>
                                <circle cx=128 cy=128 r=40 fill="none"/>
                            }.into_any()
                        }}
                    </svg>
                </ActionIcon>
            }.into_any()))
        } else if !password && !clear_label.is_empty() {
            RightSection::when(
                move || !value.with(String::is_empty) && !readonly.get() && !disabled.get(),
                move || {
                    view! {
                        <InputClearButton aria_label=clear_label.clone() on_clear=Callback::new(move|_|{
                            change(String::new());if let Some(input)=node_ref.get_untracked(){let _=input.focus();}
                        })/>
                    }
                },
            )
        } else {
            RightSection::Static(right.map(ViewFnOnce::run))
        };
        field.wrap(control, left.map(ViewFnOnce::run), end, false, false)
    }
}

macro_rules! text_field {
    ($name:ident,$type:literal) => {
        #[component]
        pub fn $name(
            #[prop(optional, into)] id: Option<String>,
            #[prop(optional, into)] name: String,
            #[prop(default=$type.into(),into)] input_type: String,
            #[prop(optional)] value: Option<RwSignal<String>>,
            #[prop(optional, into)] default_value: String,
            #[prop(optional, into)] aria_label: String,
            #[prop(optional, into)] placeholder: String,
            #[prop(optional, into)] label: String,
            #[prop(optional, into)] description: String,
            #[prop(optional, into)] error: Signal<String>,
            #[prop(optional, into)] success: Signal<String>,
            #[prop(default="sm".into(),into)] size: String,
            #[prop(default="default".into(),into)] variant: String,
            #[prop(optional, into)] radius: String,
            #[prop(optional, into)] disabled: Signal<bool>,
            #[prop(optional, into)] readonly: Signal<bool>,
            #[prop(optional)] required: bool,
            #[prop(optional)] autofocus: bool,
            #[prop(optional, into)] autocomplete: String,
            #[prop(optional)] max_length: Option<usize>,
            #[prop(optional)] input_ref: NodeRef<leptos::html::Input>,
            #[prop(optional)] on_input: Option<Callback<String>>,
            #[prop(optional)] on_keydown: Option<Callback<KeyboardEvent>>,
            #[prop(optional, into)] left_section: Option<ViewFnOnce>,
            #[prop(optional, into)] right_section: Option<ViewFnOnce>,
            #[prop(optional, into)] clear_label: String,
            #[prop(optional)] styles: Styles,
        ) -> impl IntoView {
            let field = Field {
                name: stringify!($name),
                id: id.unwrap_or_else(|| crate::theme::id("input")),
                size,
                label,
                description,
                error,
                success,
                required,
                variant,
                radius,
                disabled,
                styles: styles.resolve(stringify!($name)),
            };
            InputControl {
                field,
                value: value.unwrap_or_else(|| RwSignal::new(default_value)),
                placeholder,
                name,
                input_type,
                aria_label,
                autocomplete,
                autofocus,
                max_length,
                readonly,
                node_ref: input_ref,
                on_input,
                on_keydown,
                left: left_section,
                right: right_section,
                clear_label,
            }
            .draw()
        }
    };
}
text_field!(Input, "text");
text_field!(TextInput, "text");
text_field!(PasswordInput, "password");

// Measure a detached copy rather than shrinking the live input, which moves the caret
// and scrolls its ancestors. Copy computed lengths so scrollHeight rounds as in Mantine.
fn autosize_textarea(
    node: NodeRef<leptos::html::Textarea>,
    value: RwSignal<String>,
    min_rows: usize,
    max_rows: Option<usize>,
) {
    use gloo_events::EventListener;
    use wasm_bindgen::JsCast;

    Effect::new(move |_| {
        let Some(el) = node.get() else { return };
        let Ok(Some(style)) = window().get_computed_style(&el) else {
            return;
        };
        let mirror = document()
            .create_element("textarea")
            .unwrap()
            .unchecked_into::<web_sys::HtmlTextAreaElement>();
        let sizing = web_sys::HtmlElement::style(&mirror);
        sizing.set_css_text("position:absolute;visibility:hidden;top:0;right:0;display:block;overflow:hidden;height:0;min-height:0;max-height:none");
        let change = Trigger::new();
        let mut width = el.offset_width();
        let observed = el.clone();
        crate::dom::observe(&[&el], move || {
            let next = observed.offset_width();
            if width != next {
                width = next;
                change.notify();
            }
        });
        StoredValue::new_local(EventListener::new(&window(), "resize", move |_| {
            change.notify()
        }));
        StoredValue::new_local(EventListener::new(
            &document().fonts(),
            "loadingdone",
            move |_| change.notify(),
        ));
        if let Some(form) = el.form() {
            StoredValue::new_local(EventListener::new(&form, "reset", move |_| {
                request_animation_frame(move || {
                    if let Some(el) = node.get_untracked() {
                        value.set(el.value());
                    }
                });
            }));
        }
        Effect::new(move |_| {
            change.track();
            value.track();
            for name in [
                "width",
                "box-sizing",
                "border-width",
                "padding",
                "font-family",
                "font-size",
                "font-style",
                "font-weight",
                "letter-spacing",
                "line-height",
                "tab-size",
                "text-indent",
                "text-rendering",
                "text-transform",
                "word-break",
                "word-spacing",
                "scrollbar-gutter",
            ] {
                let _ =
                    sizing.set_property(name, &style.get_property_value(name).unwrap_or_default());
            }
            let px = |name| crate::dom::css_px(&style, name);
            let padding = px("padding-top") + px("padding-bottom");
            let border = px("border-top-width") + px("border-bottom-width");
            let mut text = el.value();
            if text.is_empty() {
                text = el.placeholder();
            }
            let body = document().body().unwrap();
            let _ = body.append_child(&mirror);
            mirror.set_value(if text.is_empty() { "x" } else { &text });
            let content = f64::from(mirror.scroll_height()) - padding;
            mirror.set_value("x");
            let row = f64::from(mirror.scroll_height()) - padding;
            mirror.remove();
            let mut height = content.max(row * min_rows as f64);
            if let Some(max) = max_rows {
                height = height.min(row * max as f64);
            }
            if style.get_property_value("box-sizing").as_deref() == Ok("border-box") {
                height += padding + border;
            }
            let _ = web_sys::HtmlElement::style(&el).set_property_with_priority(
                "height",
                &format!("{height}px"),
                "important",
            );
        });
    });
}

#[component]
pub fn Textarea(
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] name: String,
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(optional, into)] success: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional)] required: bool,
    #[prop(optional)] autosize: bool,
    #[prop(optional)] rows: Option<usize>,
    #[prop(optional)] max_rows: Option<usize>,
    #[prop(optional)] on_input: Option<Callback<String>>,
    #[prop(optional)] on_blur: Option<Callback<()>>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let field = Field {
        name: "Textarea",
        id: id.unwrap_or_else(|| crate::theme::id("input")),
        label,
        description,
        error,
        success,
        size,
        variant,
        radius,
        disabled,
        required,
        styles: styles.resolve("Textarea"),
    };
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let has_error = move || flag(!error.with(String::is_empty));
    let node = NodeRef::<leptos::html::Textarea>::new();
    if autosize {
        autosize_textarea(node, value, rows.unwrap_or(1), max_rows);
    }
    let control = view! {<textarea node_ref=node id=field.id.clone() name=opt(name) aria-label=opt(aria_label) aria-describedby=field.described()
    class=field.class("input",css::INPUT) style=field.styles.css("input","")
    data-variant=field.variant.clone() data-error=has_error aria-invalid=has_error rows=rows
    data-no-overflow=flag(autosize&&max_rows.is_none())
    placeholder=opt(placeholder) required=required readonly=move||readonly.get() disabled=move||disabled.get()
    prop:defaultValue=value.get_untracked() prop:value=move||value.get() on:input=move|ev|{
        let next=event_target_value(&ev);
        value.set(next.clone());
        if let Some(f)=on_input{f.run(next);}
    } on:blur=move|_|if let Some(f)=on_blur{f.run(());}></textarea>};
    field.wrap(control.into_any(), None, None, true, false)
}

#[component]
pub fn JsonInput(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional, into)] label: String,
    #[prop(default="Invalid JSON".into(),into)] validation_error: String,
    #[prop(optional)] format_on_blur: bool,
    #[prop(optional)] autosize: bool,
    #[prop(default = 3)] rows: usize,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let error = RwSignal::new(String::new());
    let check = Callback::new(move |_| {
        let text = value.get_untracked();
        if text.trim().is_empty() {
            error.set(String::new());
            return;
        }
        match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(v) => {
                error.set(String::new());
                if format_on_blur {
                    value.set(serde_json::to_string_pretty(&v).unwrap());
                }
            }
            Err(_) => error.set(validation_error.clone()),
        }
    });
    view! {<Textarea value label error rows autosize on_blur=check styles=Styles::default().style("input","font-family:var(--mantine-font-family-monospace)")/>}
}

#[component]
pub fn NativeSelect(
    data: Vec<Choice>,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] name: String,
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] required: bool,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let field = Field {
        name: "NativeSelect",
        id: id.unwrap_or_else(|| crate::theme::id("input")),
        label,
        description,
        error,
        size,
        variant,
        radius,
        disabled,
        required,
        styles: styles.resolve("NativeSelect"),
        ..Field::default()
    };
    let value = value.unwrap_or_else(|| {
        RwSignal::new(
            data.iter()
                .find(|v| !v.disabled)
                .map(|v| v.value.clone())
                .unwrap_or_default(),
        )
    });
    let options=data.chunk_by(|a,b|a.group==b.group).map(|group|{
        let children=group.iter().map(|v|view!{<option value=v.value.clone() disabled=v.disabled>{v.label.clone()}</option>}).collect_view();
        if let Some(label)=&group[0].group{view!{<optgroup label=label.clone()>{children}</optgroup>}.into_any()}else{children.into_any()}
    }).collect_view();
    let select = view! {<select id=field.id.clone() name=opt(name) aria-label=opt(aria_label) class=field.class("input",css::INPUT)
    style=field.styles.css("input","") data-variant=field.variant.clone()
    aria-invalid=move||flag(!error.with(String::is_empty)) aria-describedby=field.described()
    disabled=move||disabled.get() required=required prop:value=move||value.get() on:change=move|ev|{
        let next=event_target_value(&ev);
        value.set(next.clone());
        if let Some(f)=on_change{f.run(next);}
    }>{options}</select>};
    let end = view! {<ComboboxChevron size=field.size.clone() error/>};
    field.wrap(select.into_any(), None, Some(end.into_any()), false, true)
}

const CHEVRON_PATH: &str = "M4.93179 5.43179C4.75605 5.60753 4.75605 5.89245 4.93179 6.06819C5.10753 6.24392 5.39245 6.24392 5.56819 6.06819L7.49999 4.13638L9.43179 6.06819C9.60753 6.24392 9.89245 6.24392 10.0682 6.06819C10.2439 5.89245 10.2439 5.60753 10.0682 5.43179L7.81819 3.18179C7.73379 3.0974 7.61933 3.04999 7.49999 3.04999C7.38064 3.04999 7.26618 3.0974 7.18179 3.18179L4.93179 5.43179ZM10.0682 9.56819C10.2439 9.39245 10.2439 9.10753 10.0682 8.93179C9.89245 8.75606 9.60753 8.75606 9.43179 8.93179L7.49999 10.8636L5.56819 8.93179C5.39245 8.75606 5.10753 8.75606 4.93179 8.93179C4.75605 9.10753 4.75605 9.39245 4.93179 9.56819L7.18179 11.8182C7.35753 11.9939 7.64245 11.9939 7.81819 11.8182L10.0682 9.56819Z";

#[component]
pub fn ComboboxChevron(
    #[prop(default="sm".into(),into)] size: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let styles = styles.resolve("ComboboxChevron");
    let style = format!(
        "--combobox-chevron-size:{}",
        size_var("combobox-chevron-size", &size)
    );
    view! {<svg class=styles.classes("chevron",crate::classes::combobox::CHEVRON) data-combobox-chevron="true"
        data-error=move||opt(error.get()) style=styles.css("chevron",&style) data-size=size
        viewBox="0 0 15 15" fill="none" aria-hidden="true">
        <path d=CHEVRON_PATH fill="currentColor" fill-rule="evenodd" clip-rule="evenodd"/>
    </svg>}
}

#[component]
pub fn InputLabel(
    #[prop(optional, into)] html_for: String,
    #[prop(optional, into)] size: String,
    #[prop(optional)] required: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let mut vars = String::new();
    set(&mut vars, "--input-label-size", &font_size(&size));
    let field = Field {
        styles,
        ..Default::default()
    };
    view! {<label for=opt(html_for) class=field.class("label",css::LABEL) data-size=opt(size)
        style=field.styles.css("label",&vars) data-required=flag(required)>
        {children()}{required.then(||view!{<span class=field.class("required",css::REQUIRED) aria-hidden="true">" *"</span>})}
    </label>}
}

macro_rules! input_message {
    ($component:ident,$part:literal,$class:ident)=>{
        #[component]
        pub fn $component(
            #[prop(optional,into)] size:String,
            #[prop(optional)] styles:Styles,
            children:Children,
        )->impl IntoView{
            let field=Field{styles,..Default::default()};
            view!{<p class=field.class($part,css::$class) style=message_style(&field.styles,$part,&size) data-size=opt(size)>{children()}</p>}
        }
    }
}
input_message!(InputDescription, "description", DESCRIPTION);
input_message!(InputError, "error", ERROR);
input_message!(InputSuccess, "success", SUCCESS);

#[component]
pub fn InputPlaceholder(#[prop(optional)] styles: Styles, children: Children) -> impl IntoView {
    view! {<span class=styles.classes("placeholder",css::PLACEHOLDER)
    style=styles.css("placeholder","")>{children()}</span>}
}

#[component]
pub fn InputClearButton(
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="Clear".into(),into)] aria_label: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] on_clear: Option<Callback<()>>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let mut styles = styles.resolve("InputClearButton");
    let value = styles.css("root", "pointer-events:all;background:var(--input-bg)");
    styles = styles.style("root", value);
    view! {<CloseButton variant="transparent" size styles disabled attr:aria-label=aria_label
    on:mousedown=move|e|e.prevent_default() on:click=move|_|if let Some(f)=on_clear{f.run(())}/>}
}

#[component]
pub fn InputClearSection(
    #[prop(into)] clearable: Signal<bool>,
    #[prop(into)] clear_section: ViewFn,
    #[prop(optional, into)] right_section: Option<ViewFn>,
    #[prop(optional, into)] default_right_section: Option<ViewFn>,
    #[prop(default = "sm".into(), into)] size: String,
    #[prop(default = "both")] mode: &'static str,
) -> impl IntoView {
    let gap = match size.as_str() {
        "xs" => 7,
        "md" => 10,
        "lg" => 12,
        "xl" => 15,
        _ => 8,
    };
    move || {
        let clear = clearable.get() && mode != "rightSection";
        let right = if mode == "clear" {
            None
        } else {
            right_section.as_ref()
        }
        .or(default_right_section.as_ref());
        if clear
            && mode == "both"
            && let Some(right) = right
        {
            view! {<div data-combined-clear-section="true"
                style=format!("display:flex;gap:2px;align-items:center;padding-inline-end:{gap}px")>
                {clear_section.run()}{right.run()}
            </div>}
            .into_any()
        } else if clear {
            clear_section.run()
        } else if let Some(right) = right {
            right.run()
        } else {
            ().into_any()
        }
    }
}
