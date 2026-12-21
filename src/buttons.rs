use crate::{
    classes::{
        action_icon as ai, burger, button as btn, close_button as close, loader, toggle,
        unstyled_button,
    },
    theme::*,
};
use leptos::prelude::*;

#[component]
pub fn Loader(
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] kind: String,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let styles = styles.resolve("Loader");
    let mut vars = String::new();
    set(&mut vars, "--loader-size", &size_var("loader-size", &size));
    set(&mut vars, "--loader-color", &crate::color(&color));
    let (shape, child) = match kind.as_str() {
        "dots" => (loader::DOTS_LOADER, Some(loader::DOT)),
        "bars" => (loader::BARS_LOADER, Some(loader::BAR)),
        _ => (loader::OVAL_LOADER, None),
    };
    let class = styles.classes(
        "root",
        &join(&[if children.is_some() { "" } else { shape }, loader::ROOT]),
    );
    view! { <span class=class style=styles.css("root",&vars)>
        {children.map(|children|children()).or_else(||child.map(|class|(0..3).map(|_|view!{<span class=class></span>}).collect_view().into_any()))}
    </span> }
}

#[component]
pub fn UnstyledButton(
    #[prop(default="button".to_string(),into)] button_type: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("UnstyledButton");
    view! { <button type=button_type class=styles.classes("root",&join(&["mantine-focus-auto",unstyled_button::ROOT]))
    style=styles.css("root","") disabled=move||disabled.get()>{children()}</button> }
}

fn control_class(styles: &Styles, root: &str) -> String {
    styles.classes(
        "root",
        &join(&["mantine-focus-auto", root, unstyled_button::ROOT]),
    )
}

pub(crate) fn control_vars(
    prefix: &str,
    size: &str,
    radius: &str,
    color: &str,
    variant: &str,
    auto_contrast: Option<bool>,
) -> String {
    let colors = use_theme().variant(color, variant, auto_contrast);
    let mut css = if color.is_empty() && variant.is_empty() {
        format!("--{prefix}-color:{};", colors.color)
    } else {
        colors.css(prefix)
    };
    set(
        &mut css,
        &format!("--{prefix}-radius"),
        &crate::radius(radius),
    );
    if matches!(prefix, "button" | "section") {
        for suffix in ["height", "padding-x"] {
            let key = format!("{prefix}-{suffix}");
            set(&mut css, &format!("--{key}"), &size_var(&key, size));
        }
        set(
            &mut css,
            &format!("--{prefix}-fz"),
            &font_size(size.trim_start_matches("compact-")),
        );
    } else if !size.is_empty() {
        let key = format!("{prefix}-size");
        set(&mut css, &format!("--{key}"), &size_var(&key, size));
    }
    css
}

#[component]
pub fn Button(
    #[prop(default="button".to_string(),into)] button_type: String,
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] justify: String,
    #[prop(optional)] auto_contrast: Option<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] loading: Signal<bool>,
    #[prop(optional)] full_width: bool,
    #[prop(optional, into)] left_section: Option<ViewFnOnce>,
    #[prop(optional, into)] right_section: Option<ViewFnOnce>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Button");
    let mut vars = control_vars("button", &size, &radius, &color, &variant, auto_contrast);
    set(&mut vars, "--button-justify", &justify);
    let section = |pos: &'static str, view: ViewFnOnce| view! {<span class=styles.classes("section",btn::SECTION) style=styles.css("section","") data-position=pos>{view.run()}</span>};
    let busy = move || flag(loading.get());
    let inactive = move || disabled.get() || loading.get();
    let loader = styles.classes("loader", btn::LOADER);
    let left = flag(left_section.is_some());
    let right = flag(right_section.is_some());
    view! {
        <button type=button_type class=control_class(&styles,btn::ROOT)
            class:mantine-active=move||!inactive()
            style=styles.css("root",&vars) data-variant=opt(variant) data-size=opt(size)
            disabled=inactive data-disabled=move||flag(disabled.get()) data-loading=busy data-block=flag(full_width)
            data-with-left-section=left data-with-right-section=right>
            {move||loading.get().then(||view!{
                <span class=loader.clone() aria-hidden="true" style="transition:transform 150ms ease,opacity 150ms ease;transform:translate(-50%,calc(-50% + 0.0625rem * var(--mantine-scale)))">
                    <Loader size="calc(var(--button-height) / 1.8)" color="var(--button-color)"/>
                </span>
            })}
            <span class=styles.classes("inner",btn::INNER) style=styles.css("inner","")>
                {left_section.map(|v|section("left",v))}
                <span class=styles.classes("label",btn::LABEL) style=styles.css("label","") data-loading=busy>{children()}</span>
                {right_section.map(|v|section("right",v))}
            </span>
        </button>
    }
}

#[component]
pub fn ActionIcon(
    #[prop(default="button".to_string(),into)] button_type: String,
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] auto_contrast: Option<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] loading: Signal<bool>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("ActionIcon");
    let vars = control_vars("ai", &size, &radius, &color, &variant, auto_contrast);
    let inactive = move || disabled.get() || loading.get();
    let busy = move || flag(loading.get());
    let loader = styles.classes("loader", ai::LOADER);
    view! {
        <button type=button_type class=control_class(&styles,ai::ROOT) class:mantine-active=move||!inactive()
            style=styles.css("root",&vars) data-variant=opt(variant) data-size=opt(size)
            disabled=inactive data-disabled=move||flag(disabled.get()) data-loading=busy aria-busy=busy>
            {move||loading.get().then(||view!{
                <span class=loader.clone() aria-hidden="true">
                    <Loader size="calc(var(--ai-size) * 0.55)" color="var(--ai-color)"/>
                </span>
            })}
            <span class=styles.classes("icon",ai::ICON) style=styles.css("icon","") data-loading=busy>{children()}</span>
        </button>
    }
}

const CLOSE_PATH: &str = "M11.7816 4.03157C12.0062 3.80702 12.0062 3.44295 11.7816 3.2184C11.5571 2.99385 11.193 2.99385 10.9685 3.2184L7.50005 6.68682L4.03164 3.2184C3.80708 2.99385 3.44301 2.99385 3.21846 3.2184C2.99391 3.44295 2.99391 3.80702 3.21846 4.03157L6.68688 7.49999L3.21846 10.9684C2.99391 11.193 2.99391 11.557 3.21846 11.7816C3.44301 12.0061 3.80708 12.0061 4.03164 11.7816L7.50005 8.31316L10.9685 11.7816C11.193 12.0061 11.5571 12.0061 11.7816 11.7816C12.0062 11.557 12.0062 11.193 11.7816 10.9684L8.31322 7.49999L11.7816 4.03157Z";

#[component]
pub fn CloseIcon(
    #[prop(default="var(--cb-icon-size, 70%)".into(),into)] size: String,
) -> impl IntoView {
    view! { <svg viewBox="0 0 15 15" fill="none" xmlns="http://www.w3.org/2000/svg" style=format!("width:{size};height:{size}") aria-hidden="true">
        <path d=CLOSE_PATH fill="currentColor" fill-rule="evenodd" clip-rule="evenodd"/>
    </svg> }
}

#[component]
pub fn CloseButton(
    #[prop(default="subtle".into(),into)] variant: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] icon_size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let styles = styles.resolve("CloseButton");
    let mut vars = String::new();
    set(&mut vars, "--cb-size", &size_var("cb-size", &size));
    set(&mut vars, "--cb-icon-size", &length(&icon_size));
    set(&mut vars, "--cb-radius", &crate::radius(&radius));
    let root = join(&[
        if variant == "subtle" {
            close::ROOT_SUBTLE
        } else {
            ""
        },
        close::ROOT,
    ]);
    view! { <button type="button" class=control_class(&styles,&root)
        class:mantine-active=move||!disabled.get() style=styles.css("root",&vars)
        data-size=opt(size) data-variant=variant disabled=move||disabled.get() data-disabled=move||flag(disabled.get())>
        {children.map(|v|v()).unwrap_or_else(||view!{<CloseIcon/>}.into_any())}
    </button> }
}

macro_rules! group {
    ($name:ident, $part:ident, $prefix:literal) => {
        #[component]
        pub fn $name(
            #[prop(default="horizontal".into(),into)] orientation:String,
            #[prop(optional,into)] border_width:String,
            #[prop(optional)] styles:Styles,
            children:Children
        )->impl IntoView{
            let styles=styles.resolve(stringify!($name));
            let mut vars=String::new();
            set(&mut vars,concat!("--",$prefix,"-border-width"),&length(&border_width));
            view!{<div role="group" class=styles.classes("group",$part::GROUP) data-orientation=orientation style=styles.css("group",&vars)>{children()}</div>}
        }
    };
}
group!(ButtonGroup, btn, "button");
group!(ActionIconGroup, ai, "ai");

macro_rules! section {
    ($name:ident,$part:ident) => {
        #[component]
        pub fn $name(
            #[prop(optional,into)] size:String,
            #[prop(optional,into)] color:String,
            #[prop(optional,into)] variant:String,
            #[prop(optional,into)] radius:String,
            #[prop(optional)] auto_contrast:Option<bool>,
            #[prop(optional)] styles:Styles,
            children:Children
        )->impl IntoView{
            let styles = styles.resolve(stringify!($name));
            let vars = control_vars("section",&size,&radius,&color,&variant,auto_contrast);
            view!{<div class=styles.classes("groupSection",$part::GROUP_SECTION) style=styles.css("groupSection",&vars)
                data-size=opt(size) data-variant=opt(variant)>{children()}</div>}
        }
    };
}
section!(ButtonGroupSection, btn);
section!(ActionIconGroupSection, ai);

#[component]
pub fn Burger(
    #[prop(optional, into)] opened: Signal<bool>,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] line_size: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let styles = styles.resolve("Burger");
    let mut css = String::new();
    set(&mut css, "--burger-size", &size_var("burger-size", &size));
    set(&mut css, "--burger-color", &crate::color(&color));
    set(&mut css, "--burger-line-size", &length(&line_size));
    view! {<button type="button" class=control_class(&styles,burger::ROOT) style=styles.css("root",&css) data-size=opt(size)>
        <div class=styles.classes("burger",burger::BURGER) data-reduce-motion="true" data-opened=move||flag(opened.get())></div>
    </button>}
}

#[component]
pub fn Toggle(
    #[prop(optional)] active: Option<RwSignal<bool>>,
    #[prop(optional)] default_active: bool,
    #[prop(optional)] on_active_change: Option<Callback<bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(default="filled".into(),into)] variant: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] auto_width: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let active = active.unwrap_or_else(|| RwSignal::new(default_active));
    let colors = use_theme().variant(&color, &variant, None);
    let mut vars = format!(
        "--toggle-active-bg:{};--toggle-active-hover:{};--toggle-active-color:{};",
        colors.background, colors.hover, colors.color
    );
    set(&mut vars, "--toggle-size", &size_var("toggle-size", &size));
    set(&mut vars, "--toggle-radius", &crate::radius(&radius));
    view! { <button type="button" class=styles.classes("root",&join(&["mantine-focus-auto",toggle::ROOT]))
    style=styles.css("root",&vars) data-size=opt(size) data-variant=variant data-auto-width=flag(auto_width)
    disabled=move||disabled.get() data-disabled=move||flag(disabled.get()) aria-disabled=move||flag(disabled.get())
    aria-pressed=move||active.get().to_string() data-active=move||flag(active.get())
    on:click=move|_|{
        let next=!active.get_untracked();
        active.set(next);
        if let Some(f)=on_active_change{f.run(next);}
    }>{children()}</button> }
}
