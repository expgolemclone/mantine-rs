use crate::{
    UnstyledButton,
    classes::{self as c, inline_input as ii},
    input::{Choice, Field, message_style},
    theme::*,
};
use leptos::{context::Provider, either::Either, prelude::*};

#[component]
pub fn Fieldset(
    #[prop(optional, into)] legend: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    use c::fieldset as css;
    let mut vars = String::new();
    set(&mut vars, "--fieldset-radius", &crate::radius(&radius));
    let kind = match variant.as_str() {
        "filled" => css::ROOT_FILLED,
        "unstyled" => css::ROOT_UNSTYLED,
        _ => css::ROOT_DEFAULT,
    };
    let title = if variant == "unstyled" {
        css::LEGEND_UNSTYLED
    } else {
        ""
    };
    view! {<fieldset class=styles.classes("root",&join(&[kind,css::ROOT])) style=styles.css("root",&vars)
        data-variant=variant disabled=move||disabled.get()>
        {opt(legend).map(|t|view!{<legend class=styles.classes("legend",&join(&[title,css::LEGEND]))>{t}</legend>})}
        {children()}
    </fieldset>}
}

#[derive(Clone, Copy)]
enum Selection {
    Single(RwSignal<String>, Option<Callback<String>>),
    Many(RwSignal<Vec<String>>, Option<Callback<Vec<String>>>),
}
impl Selection {
    fn selected(self, item: &str) -> bool {
        match self {
            Self::Single(s, _) => s.with(|v| v == item),
            Self::Many(s, _) => s.with(|v| v.iter().any(|i| i == item)),
        }
    }
    fn set(self, item: String, selected: bool) {
        match self {
            Self::Single(s, f) => {
                if selected {
                    s.set(item.clone());
                    if let Some(f) = f {
                        f.run(item);
                    }
                }
            }
            Self::Many(s, f) => {
                s.update(|v| {
                    v.retain(|i| *i != item);
                    if selected {
                        v.push(item);
                    }
                });
                if let Some(f) = f {
                    f.run(s.get_untracked());
                }
            }
        }
    }
}

#[derive(Clone)]
struct ChoiceGroup {
    kind: &'static str,
    name: String,
    selection: Selection,
    readonly: Signal<bool>,
    size: String,
}

macro_rules! group {
    ($name:ident,$kind:literal,$type:ty,$mode:ident,$role:literal)=>{
        #[component]
        pub fn $name(
            #[prop(optional)] value:Option<RwSignal<$type>>,
            #[prop(optional,into)] default_value:$type,
            #[prop(optional)] on_change:Option<Callback<$type>>,
            #[prop(optional,into)] name:String,
            #[prop(optional,into)] size:String,
            #[prop(optional,into)] label:String,
            #[prop(optional,into)] description:String,
            #[prop(optional,into)] error:Signal<String>,
            #[prop(optional,into)] readonly:Signal<bool>,
            #[prop(optional)] required:bool,
            #[prop(optional)] styles:Styles,
            children:Children
        )->impl IntoView{
            let id=id($kind);
            let label_id=(!label.is_empty()).then(||format!("{id}-label"));
            let name=if name.is_empty(){id.clone()}else{name};
            let selection=Selection::$mode(value.unwrap_or_else(||RwSignal::new(default_value)),on_change);
            let ctx=ChoiceGroup{kind:$kind,name,selection,readonly,size:size.clone()};
            let field=Field{name:stringify!($name),id,label,description,error,required,styles,
                size:if size.is_empty(){"sm".into()}else{size},..Default::default()};
            field.label_wrap(view!{
                <div role=$role aria-labelledby=label_id aria-describedby=field.described() aria-required=flag(required)>
                    <Provider value=ctx>{children()}</Provider>
                </div>
            }.into_any())
        }
    }
}
group!(CheckboxGroup, "checkbox", Vec<String>, Many, "group");
group!(SwitchGroup, "switch", Vec<String>, Many, "group");
group!(RadioGroup, "radio", String, Single, "radiogroup");

#[component]
pub fn ChipGroup(
    #[prop(optional)] value: Option<RwSignal<Vec<String>>>,
    #[prop(optional)] default_value: Vec<String>,
    #[prop(optional)] on_change: Option<Callback<Vec<String>>>,
    #[prop(optional)] multiple: bool,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] readonly: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let name = if name.is_empty() { id("chip") } else { name };
    let values = value.unwrap_or_else(|| RwSignal::new(default_value));
    let selection = if multiple {
        Selection::Many(values, on_change)
    } else {
        let current =
            RwSignal::new(values.with_untracked(|v| v.first().cloned().unwrap_or_default()));
        Effect::new(move |_| current.set(values.with(|v| v.first().cloned().unwrap_or_default())));
        Selection::Single(
            current,
            Some(Callback::new(move |item: String| {
                values.set(vec![item]);
                if let Some(f) = on_change {
                    f.run(values.get_untracked());
                }
            })),
        )
    };
    let ctx = ChoiceGroup {
        kind: "chip",
        name,
        selection,
        readonly,
        size: String::new(),
    };
    view! {<Provider value=ctx>{children()}</Provider>}
}

struct Binding {
    checked: Signal<bool>,
    change: Callback<bool>,
    name: Option<String>,
    size: String,
    radio: bool,
    readonly: Signal<bool>,
}

fn binding(
    kind: &'static str,
    name: String,
    value: &str,
    mut size: String,
    initial: bool,
    checked: Option<RwSignal<bool>>,
    on_change: Option<Callback<bool>>,
) -> Binding {
    let group = use_context::<ChoiceGroup>().filter(|group| group.kind == kind);
    let local = checked.unwrap_or_else(|| RwSignal::new(initial));
    let (name, readonly, selection) = if let Some(group) = group {
        if size.is_empty() {
            size = group.size;
        }
        (Some(group.name), group.readonly, Some(group.selection))
    } else {
        (opt(name), false.into(), None)
    };
    let radio = kind == "radio" || matches!(selection, Some(Selection::Single(..)));
    let item = StoredValue::new(value.to_owned());
    let checked = Signal::derive(move || {
        selection.map_or_else(|| local.get(), |s| item.with_value(|i| s.selected(i)))
    });
    let change = Callback::new(move |selected: bool| {
        if readonly.get_untracked() {
            return;
        }
        if let Some(g) = selection {
            g.set(item.get_value(), selected);
        } else {
            local.set(selected);
        }
        if let Some(f) = on_change {
            f.run(selected);
        }
    });
    Binding {
        checked,
        change,
        name,
        size,
        radio,
        readonly,
    }
}

pub(crate) fn checkmark(class: String, indeterminate: Signal<bool>) -> AnyView {
    let style = class.is_empty().then_some("width:60%;height:60%");
    view!{<svg viewBox=move||if indeterminate.get(){"0 0 32 6"}else{"0 0 10 7"} fill="none" aria-hidden="true" class=class style=style>
        {move||if indeterminate.get(){
            Either::Left(view!{<rect width="32" height="6" fill="currentColor" rx="3"/>})
        }else{
            Either::Right(view!{<path d="M4 4.586L1.707 2.293A1 1 0 1 0 .293 3.707l3 3a.997.997 0 0 0 1.414 0l5-5A1 1 0 1 0 8.293.293L4 4.586z"
                fill="currentColor" fill-rule="evenodd" clip-rule="evenodd"/>})
        }}
    </svg>}.into_any()
}
#[component]
pub fn CheckIcon(
    #[prop(optional, into)] indeterminate: Signal<bool>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    checkmark(
        if class.is_empty() {
            "mantine-CheckIcon-root".into()
        } else {
            class
        },
        indeterminate,
    )
}

#[component]
pub fn RadioIcon(#[prop(optional, into)] class: String) -> impl IntoView {
    radio_icon(class)
}

fn radio_icon(class: String) -> AnyView {
    view! {<svg viewBox="0 0 5 5" fill="none" aria-hidden="true" class=class>
        <circle cx=2.5 cy=2.5 r=2.5 fill="currentColor"/>
    </svg>}
    .into_any()
}

fn choice_vars(
    kind: &str,
    variant: &str,
    size: &str,
    radius: &str,
    color: &str,
    icon_color: &str,
) -> String {
    let mut vars = String::new();
    let theme = use_theme();
    let token = if color.is_empty() {
        &theme.primary_color
    } else {
        color
    };
    let palette = theme.variant(token, variant, None);
    let mut add = |key: &str, value: String| set(&mut vars, &format!("--{kind}-{key}"), &value);
    add("radius", crate::radius(radius));
    if kind == "switch" {
        for k in [
            "height",
            "width",
            "thumb-size",
            "label-font-size",
            "track-label-padding",
        ] {
            add(k, size_var(&format!("switch-{k}"), size));
        }
        add("color", theme.resolve_color(color));
    } else {
        add("size", size_var(&format!("{kind}-size"), size));
        add(
            "color",
            if matches!(variant, "outline" | "light") {
                palette.color.clone()
            } else {
                theme.resolve_color(token)
            },
        );
        if variant == "light" {
            add("bg", palette.background);
        }
        if !icon_color.is_empty() {
            add("icon-color", theme.resolve_color(icon_color));
        } else if variant == "light" {
            add("icon-color", palette.color);
        } else if theme.auto_contrast {
            add("icon-color", theme.contrast(token));
        }
        if kind == "radio" {
            add("icon-size", size_var("radio-icon-size", size));
        }
    }
    set(&mut vars, "--label-fz", &font_size(size));
    set(&mut vars, "--label-lh", &size_var("label-lh", size));
    vars
}

struct Inline {
    id: String,
    label: String,
    position: String,
    description: String,
    error: Signal<String>,
    disabled: Signal<bool>,
    required: bool,
    aria_label: String,
    styles: Styles,
    indeterminate: Signal<bool>,
    on_label: String,
    off_label: String,
    icon: Option<ViewFnOnce>,
}

impl Inline {
    fn render(
        self,
        kind: &'static str,
        bind: Binding,
        value: String,
        vars: String,
        variant: String,
    ) -> AnyView {
        use c::{checkbox as cb, radio as r, switch as sw};
        let Self {
            id,
            label,
            position,
            description,
            error,
            disabled,
            required,
            aria_label,
            styles,
            indeterminate,
            on_label,
            off_label,
            icon,
        } = self;
        let Binding {
            checked,
            change,
            name,
            size,
            readonly,
            ..
        } = bind;
        let (component, root, inner, base, flavor) = match kind {
            "checkbox" => (
                "Checkbox",
                cb::ROOT,
                cb::INNER,
                cb::INPUT,
                match variant.as_str() {
                    "light" => cb::INPUT_LIGHT,
                    "outline" => cb::INPUT_OUTLINE,
                    _ => "",
                },
            ),
            "radio" => (
                "Radio",
                r::ROOT,
                r::INNER,
                r::RADIO,
                match variant.as_str() {
                    "light" => r::RADIO_LIGHT,
                    "outline" => r::RADIO_OUTLINE,
                    _ => "",
                },
            ),
            _ => ("Switch", sw::ROOT, "", sw::INPUT, ""),
        };
        let styles = styles.resolve(component);
        let class = |part: &str, base: &str| {
            styles.classes(
                part,
                &base.replace("mantine-InlineInput-", &format!("mantine-{component}-")),
            )
        };
        let disabled_flag = move || flag(disabled.get());
        let selected = move || flag(checked.get());
        let error_flag = move || flag(!error.with(String::is_empty));
        let desc_id = (!description.is_empty()).then(|| format!("{id}-description"));
        let error_id = format!("{id}-error");
        let desc = desc_id.clone();
        let err = error_id.clone();
        let described = move || {
            opt(join(&[
                desc.as_deref().unwrap_or_default(),
                if error.with(String::is_empty) {
                    ""
                } else {
                    &err
                },
            ]))
        };
        let input_part = if kind == "radio" { "radio" } else { "input" };
        let input_class = class(
            input_part,
            &join(&[
                if kind == "switch" {
                    ""
                } else {
                    "mantine-focus-auto"
                },
                flavor,
                base,
            ]),
        );
        let input = view! {<input class=input_class style=styles.css(input_part,"") type=if kind=="radio"{"radio"}else{"checkbox"}
            id=id.clone() role=(kind=="switch").then_some("switch") aria-label=opt(aria_label) aria-describedby=described
            data-with-error-styles=flag(kind!="switch") data-error=error_flag
            data-indeterminate=move||flag(indeterminate.get()) prop:indeterminate=move||indeterminate.get()
            disabled=move||disabled.get() name=name value=opt(value) required=required
            prop:checked=move||checked.get() aria-readonly=move||flag(readonly.get())
            on:click=move|ev|if readonly.get_untracked(){ev.prevent_default();}
            on:change=move|ev|{change.run(event_target_checked(&ev));}
        />};
        let label_class = class("label", ii::LABEL);
        let label_style = styles.css("label", "");
        let msg = class("error", &join(&[ii::ERROR, c::input::ERROR]));
        let error_style = message_style(&styles, "error", &size);
        let text = view! {<div class=class("labelWrapper",ii::LABEL_WRAPPER) style=styles.css("labelWrapper","") data-disabled=disabled_flag>
            {opt(label).map(|text|if kind=="switch"{
                view!{<span class=label_class style=label_style data-disabled=disabled_flag>{text}</span>}.into_any()
            }else{
                view!{<label class=label_class style=label_style for=id.clone() data-disabled=disabled_flag>{text}</label>}.into_any()
            })}
            {desc_id.map(|id|view!{<p class=class("description",&join(&[ii::DESCRIPTION,c::input::DESCRIPTION])) id=id
                style=message_style(&styles,"description",&size)>{description}</p>})}
            {move||opt(error.get()).map(|v|view!{<p class=msg.clone() id=error_id.clone() style=error_style.clone()>{v}</p>})}
        </div>};
        let body = if kind == "switch" {
            let no_labels = on_label.is_empty() && off_label.is_empty();
            view!{<label class=class("body",ii::BODY) style=styles.css("body","") for=id>
                {input}
                <span class=class("track",sw::TRACK) style=styles.css("track","") data-label-position=position.clone() data-without-labels=flag(no_labels)
                    aria-hidden="true" data-disabled=disabled_flag>
                    <span class=class("thumb",sw::THUMB) style=styles.css("thumb","") data-reduce-motion="true" data-with-thumb-indicator="true">
                        {icon.map(|i|i.run())}
                    </span>
                    <span class=class("trackLabel",sw::TRACK_LABEL) style=styles.css("trackLabel","")>{move||if checked.get(){on_label.clone()}else{off_label.clone()}}</span>
                </span>
                {text}
            </label>}.into_any()
        } else {
            let icon = icon.map(|i| i.run()).unwrap_or_else(|| {
                if kind == "checkbox" {
                    checkmark(class("icon", cb::ICON), indeterminate)
                } else {
                    radio_icon(class("icon", r::ICON))
                }
            });
            view!{<div class=class("body",ii::BODY) style=styles.css("body","")>
                <div class=class("inner",inner) style=styles.css("inner","") data-label-position=position.clone()>{input}{icon}</div>
                {text}
            </div>}.into_any()
        };
        view!{<div class=class("root",&join(&[root,ii::ROOT])) style=styles.css("root",&vars)
            data-variant=opt(variant) data-size=opt(size) data-label-position=position data-checked=selected
            data-disabled=disabled_flag>{body}</div>}.into_any()
    }
}

macro_rules! inline {
    ($name:ident,$kind:literal,$variant:literal,$radius:literal) => {
        #[component]
        pub fn $name(
            #[prop(optional, into)] id: Option<String>,
            #[prop(optional, into)] name: String,
            #[prop(optional, into)] value: String,
            #[prop(optional, into)] size: String,
            #[prop(default=$radius.into(),into)] radius: String,
            #[prop(default=$variant.into(),into)] variant: String,
            #[prop(optional, into)] color: String,
            #[prop(optional, into)] icon_color: String,
            #[prop(optional, into)] label: String,
            #[prop(default="right".into(),into)] label_position: String,
            #[prop(optional, into)] aria_label: String,
            #[prop(optional, into)] description: String,
            #[prop(optional, into)] error: Signal<String>,
            #[prop(optional, into)] disabled: Signal<bool>,
            #[prop(optional)] required: bool,
            #[prop(optional)] checked: Option<RwSignal<bool>>,
            #[prop(optional)] default_checked: bool,
            #[prop(optional)] on_change: Option<Callback<bool>>,
            #[prop(optional, into)] indeterminate: Signal<bool>,
            #[prop(optional, into)] on_label: String,
            #[prop(optional, into)] off_label: String,
            #[prop(optional, into)] icon: Option<ViewFnOnce>,
            #[prop(optional)] styles: Styles,
        ) -> impl IntoView {
            let bind = binding(
                $kind,
                name,
                &value,
                size,
                default_checked,
                checked,
                on_change,
            );
            let id = id.unwrap_or_else(|| crate::theme::id($kind));
            let vars = choice_vars($kind, &variant, &bind.size, &radius, &color, &icon_color);
            Inline {
                id,
                label,
                position: label_position,
                description,
                error,
                disabled,
                required,
                aria_label,
                styles,
                indeterminate,
                on_label,
                off_label,
                icon,
            }
            .render($kind, bind, value, vars, variant)
        }
    };
}
inline!(Checkbox, "checkbox", "filled", "sm");
inline!(Radio, "radio", "", "");
inline!(Switch, "switch", "", "");

#[derive(Clone, Copy)]
struct Selected(Signal<bool>);
macro_rules! card{
    ($name:ident,$kind:literal,$css:ident)=>{
        #[component]
        pub fn $name(
            #[prop(optional,into)] value:String,
            #[prop(optional)] checked:Option<RwSignal<bool>>,
            #[prop(optional)] default_checked:bool,
            #[prop(optional,into)] disabled:Signal<bool>,
            #[prop(default=true)] with_border:bool,
            #[prop(default="var(--mantine-radius-default)".into(),into)] radius:String,
            #[prop(optional)] on_change:Option<Callback<bool>>,
            #[prop(optional)] styles:Styles,
            children:Children
        )->impl IntoView{
            let bind=binding($kind,String::new(),&value,String::new(),default_checked,checked,on_change);
            let Binding{checked,change,radio,..}=bind;
            let class=styles.classes("card",c::$css::CARD);
            let style=styles.css("card",&format!("--card-radius:{}",crate::radius(&radius)));
            view!{<UnstyledButton styles=Styles::default().class("root",class).style("root",style) disabled
                attr:role=$kind attr:aria-checked=move||checked.get().to_string() attr:data-with-border=flag(with_border)
                attr:data-checked=move||flag(checked.get()) attr:data-disabled=move||flag(disabled.get())
                on:click=move|_|change.run(radio||!checked.get_untracked())>
                <Provider value=Selected(checked)>{children()}</Provider>
            </UnstyledButton>}
        }
    }
}
card!(RadioCard, "radio", radio_card);
card!(CheckboxCard, "checkbox", checkbox_card);

macro_rules! indicator{
    ($name:ident,$kind:literal,$css:ident,$variant:literal,$radius:literal)=>{
        #[component]
        pub fn $name(
            #[prop(optional,into)] checked:Option<Signal<bool>>,
            #[prop(optional,into)] indeterminate:Signal<bool>,
            #[prop(optional,into)] disabled:Signal<bool>,
            #[prop(optional,into)] size:String,
            #[prop(default=$radius.into(),into)] radius:String,
            #[prop(default=$variant.into(),into)] variant:String,
            #[prop(optional,into)] color:String,
            #[prop(optional,into)] icon_color:String,
            #[prop(optional)] styles:Styles
        )->impl IntoView{
            use c::$css as css;
            let checked=checked.or_else(||use_context::<Selected>().map(|c|c.0)).unwrap_or_default();
            let vars=choice_vars($kind,&variant,&size,&radius,&color,&icon_color);
            let extra=match variant.as_str(){"light"=>css::INDICATOR_LIGHT,"outline"=>css::INDICATOR_OUTLINE,_=>""};
            let icon=styles.classes("icon",css::ICON);
            view!{<div class=styles.classes("indicator",&join(&[extra,css::INDICATOR])) style=styles.css("indicator",&vars)
                data-size=opt(size) data-variant=opt(variant) data-checked=move||flag(checked.get())
                data-disabled=move||flag(disabled.get()) data-indeterminate=move||flag(indeterminate.get())>
                {if $kind=="checkbox"{checkmark(icon,indeterminate)}else{radio_icon(icon)}}
            </div>}
        }
    }
}
indicator!(
    CheckboxIndicator,
    "checkbox",
    checkbox_indicator,
    "filled",
    "sm"
);
indicator!(RadioIndicator, "radio", radio_indicator, "", "");

#[component]
pub fn Chip(
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] value: String,
    #[prop(optional)] default_checked: bool,
    #[prop(optional)] checked: Option<RwSignal<bool>>,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] color: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    use c::chip as css;
    let Binding {
        name,
        checked,
        change,
        radio,
        size,
        readonly,
    } = binding(
        "chip",
        name,
        &value,
        size,
        default_checked,
        checked,
        on_change,
    );
    let id = id("chip");
    let selected = move || flag(checked.get());
    let kind = match variant.as_str() {
        "outline" => css::LABEL_OUTLINE,
        "light" => css::LABEL_LIGHT,
        _ => css::LABEL_FILLED,
    };
    let mut vars = String::new();
    if !color.is_empty() || !variant.is_empty() {
        vars = use_theme()
            .variant(
                &color,
                if variant.is_empty() {
                    "filled"
                } else {
                    &variant
                },
                None,
            )
            .css("chip");
    }
    set(&mut vars, "--chip-radius", &crate::radius(&radius));
    set(&mut vars, "--chip-fz", &font_size(&size));
    for key in ["size", "checked-padding", "padding", "icon-size", "spacing"] {
        let name = format!("chip-{key}");
        set(&mut vars, &format!("--{name}"), &size_var(&name, &size));
    }
    view! {<div class=styles.classes("root",css::ROOT) style=styles.css("root",&vars) data-size=opt(size) data-variant=opt(variant)>
        <input type=if radio{"radio"}else{"checkbox"} id=id.clone() name=name value=opt(value)
            class=styles.classes("input",css::INPUT) prop:checked=move||checked.get() disabled=move||disabled.get()
            on:click=move|e|if readonly.get_untracked(){e.prevent_default();}
            on:change=move|ev|change.run(event_target_checked(&ev))/>
        <label class=styles.classes("label",&join(&[kind,css::LABEL])) for=id
            data-checked=selected data-disabled=move||flag(disabled.get())>
            {move||checked.get().then(||view!{<span class=css::ICON_WRAPPER>{checkmark(css::CHECK_ICON.to_owned(),false.into())}</span>})}
            <span>{children()}</span>
        </label>
    </div>}
}

#[component]
pub fn FloatingIndicator(
    #[prop(into)] target: Signal<String>,
    #[prop(optional, into)] parent: Option<String>,
    #[prop(default = 150)] duration: u32,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Span>::new();
    let initialized = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(node) = node.get() else { return };
        let Some(parent) = parent
            .as_deref()
            .and_then(|s| document().get_element_by_id(s))
            .or_else(|| node.parent_element())
        else {
            return;
        };
        let Some(target) = document().get_element_by_id(&target.get()) else {
            let _ = node.set_attribute("data-hidden", "true");
            return;
        };
        let _ = node.remove_attribute("data-hidden");
        let style = web_sys::HtmlElement::style(&node);
        let (a, b) = (parent.clone(), target.clone());
        let parent_style = window().get_computed_style(&parent).unwrap().unwrap();
        let target_style = window().get_computed_style(&target).unwrap().unwrap();
        let measure = move || {
            let rect = b.get_bounding_client_rect();
            let bounds = a.get_bounding_client_rect();
            use wasm_bindgen::JsCast;
            let parent = a.unchecked_ref::<web_sys::HtmlElement>();
            let scale = |length: f64, offset: i32| {
                if offset == 0 || length == 0. {
                    1.
                } else {
                    length / f64::from(offset)
                }
            };
            let sx = scale(bounds.width(), parent.offset_width());
            let sy = scale(bounds.height(), parent.offset_height());
            // Mantine truncates each computed border. clientLeft and clientTop round instead.
            let border = |name| {
                crate::dom::css_px(&parent_style, name).trunc()
                    + crate::dom::css_px(&target_style, name).trunc()
            };
            let x = (rect.x() - bounds.x()) / sx - border("border-left-width");
            let y = (rect.y() - bounds.y()) / sy - border("border-top-width");
            let _ =
                style.set_property("transform", &format!("translateY({y}px) translateX({x}px)"));
            let _ = style.set_property("width", &format!("{}px", rect.width() / sx));
            let _ = style.set_property("height", &format!("{}px", rect.height() / sy));
        };
        measure();
        crate::dom::observe(&[&parent, &target], measure);
        if !initialized.get_untracked() {
            request_animation_frame(move || {
                initialized.try_set(true);
            });
        }
    });
    view! {<span node_ref=node class=styles.classes("root",c::floating_indicator::ROOT)
    style=styles.css("root",&format!("--transition-duration:{duration}ms"))
    data-initialized=move||flag(initialized.get()) data-reduce-motion="true"></span>}
}

#[component]
pub fn SegmentedControl(
    data: Vec<Choice>,
    #[prop(optional, into)] name: Option<String>,
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: Option<String>,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] full_width: bool,
    #[prop(optional)] vertical: bool,
    #[prop(default = true)] with_items_borders: bool,
    #[prop(default = 200)] transition_duration: u32,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    use c::segmented_control as css;
    let styles = styles.resolve("SegmentedControl");
    let name = name.unwrap_or_else(|| id("segmented"));
    let prefix = id("option");
    let value = value.unwrap_or_else(|| {
        RwSignal::new(
            default_value
                .or_else(|| data.iter().find(|i| !i.disabled).map(|i| i.value.clone()))
                .unwrap_or_default(),
        )
    });
    let mut vars = format!("--sc-transition-duration:{transition_duration}ms;");
    set(&mut vars, "--sc-radius", &crate::radius(&radius));
    set(&mut vars, "--sc-padding", &size_var("sc-padding", &size));
    set(&mut vars, "--sc-font-size", &font_size(&size));
    if color.is_empty() {
        set(&mut vars, "--sc-shadow", "var(--mantine-shadow-xs)");
    } else {
        set(&mut vars, "--sc-color", &crate::color(&color));
        set(
            &mut vars,
            "--sc-label-color",
            &use_theme().variant(&color, "filled", None).color,
        );
    }
    let orientation = vertical.then_some("vertical");
    let controls=data.into_iter().map(|option|{
        let key=StoredValue::new(option.value);
        let selected=move||value.with(|v|key.with_value(|s|s==v));
        let active=move||flag(selected());
        let disabled=move||option.disabled||disabled.get();
        let id=format!("{prefix}-{}",key.get_value());
        let control_id=format!("{id}-control");
        view!{<div id=control_id class=styles.classes("control",css::CONTROL) style=styles.css("control","") data-active=active data-orientation=orientation>
            <input id=id.clone() type="radio" class=styles.classes("input",css::INPUT) name=name.clone()
                disabled=disabled prop:checked=selected value=key.get_value() data-focus-ring="auto"
                on:click=move|ev|if readonly.get_untracked(){ev.prevent_default();}
                on:change=move|_|{
                    if readonly.get_untracked(){return;}
                    value.set(key.get_value());
                    if let Some(f)=on_change{f.run(key.get_value());}
                }/>
            <label class=styles.classes("label",css::LABEL) style=styles.css("label","") for=id data-read-only=move||flag(readonly.get())
                data-disabled=move||flag(disabled()) data-active=active>
                <span class=styles.classes("innerLabel",css::INNER_LABEL) style=styles.css("innerLabel","")>{option.label}</span>
            </label>
        </div>}
    }).collect_view();
    let target = Signal::derive(move || format!("{prefix}-{}-control", value.get()));
    view! {<div role="radiogroup" class=styles.classes("root",css::ROOT) style=styles.css("root",&vars)
        data-size=opt(size) data-orientation=orientation data-with-items-borders=flag(with_items_borders)
        data-full-width=flag(full_width) data-initialized="true" data-disabled=move||flag(disabled.get())>
        <FloatingIndicator target duration=transition_duration styles=Styles::default().class("root",styles.classes("indicator",css::INDICATOR)).style("root",styles.css("indicator",""))/>
        {controls}
    </div>}
}
