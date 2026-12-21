use crate::{CloseButton, Loader, buttons::control_vars, classes as c, theme::*};
use leptos::{context::Provider, prelude::*};
use std::fmt::Write;

#[derive(Clone, Copy)]
struct CardDirection(&'static str);

#[component]
pub fn Card(
    #[prop(optional, into)] padding: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] shadow: String,
    #[prop(optional)] with_border: bool,
    #[prop(optional)] horizontal: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Card");
    let mut vars = String::new();
    set(&mut vars, "--paper-radius", &crate::radius(&radius));
    set(
        &mut vars,
        "--paper-shadow",
        &size_var("mantine-shadow", &shadow),
    );
    set(&mut vars, "--card-padding", &spacing(&padding));
    let direction = if horizontal { "horizontal" } else { "vertical" };
    view! {<div class=styles.classes("root",&join(&[c::card::ROOT,c::paper::ROOT])) data-with-border=flag(with_border)
    style=styles.css("root",&vars) data-orientation=direction><Provider value=CardDirection(direction)>{children()}</Provider></div>}
}
#[component]
pub fn CardSection(
    #[prop(optional)] with_border: bool,
    #[prop(optional)] inherit_padding: bool,
    children: Children,
) -> impl IntoView {
    let direction = expect_context::<CardDirection>().0;
    view! {<div class=c::card::SECTION data-orientation=direction data-with-border=flag(with_border)
    data-inherit-padding=flag(inherit_padding)>{children()}</div>}
}

#[component]
pub fn ThemeIcon(
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] color: String,
    #[prop(optional)] auto_contrast: Option<bool>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("ThemeIcon");
    let vars = control_vars("ti", &size, &radius, &color, &variant, auto_contrast);
    view! {<div class=styles.classes("root",c::theme_icon::ROOT) style=styles.css("root",&vars)
    data-variant=opt(variant) data-size=opt(size)>{children()}</div>}
}

#[component]
pub fn Badge(
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] auto_contrast: Option<bool>,
    #[prop(optional)] full_width: bool,
    #[prop(optional)] circle: bool,
    #[prop(optional, into)] left_section: Option<ViewFnOnce>,
    #[prop(optional, into)] right_section: Option<ViewFnOnce>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    use c::badge as css;
    let styles = styles.resolve("Badge");
    let mut vars = String::new();
    if variant == "dot" {
        set(&mut vars, "--badge-dot-color", &crate::color(&color));
    } else if !color.is_empty() || !variant.is_empty() {
        vars = use_theme()
            .variant(&color, &variant, auto_contrast)
            .css("badge");
    }
    if !circle {
        set(&mut vars, "--badge-radius", &crate::radius(&radius));
    }
    for key in ["height", "padding-x", "fz"] {
        set(
            &mut vars,
            &format!("--badge-{key}"),
            &size_var(&format!("badge-{key}"), &size),
        );
    }
    let left = flag(left_section.is_some());
    let right = flag(right_section.is_some());
    let class = styles.classes(
        "root",
        &join(&[if variant == "dot" { css::ROOT_DOT } else { "" }, css::ROOT]),
    );
    view! {<div class=class data-variant=opt(variant) data-size=opt(size) data-block=flag(full_width)
        data-circle=flag(circle) data-with-left-section=left data-with-right-section=right style=styles.css("root",&vars)>
        {left_section.map(|v|view!{<span class=css::SECTION data-position="left">{v.run()}</span>})}
        <span class=styles.classes("label",css::LABEL) style=styles.css("label","")>{children()}</span>
        {right_section.map(|v|view!{<span class=css::SECTION data-position="right">{v.run()}</span>})}
    </div>}
}

#[component]
pub fn PillGroup(#[prop(optional, into)] gap: String, children: Children) -> impl IntoView {
    let mut vars = String::new();
    set(&mut vars, "--pg-gap", &size_var("pg-gap", &gap));
    view! {<div class=c::pill::GROUP style=vars>{children()}</div>}
}

#[component]
pub fn Pill(
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] on_remove: Option<Callback<()>>,
    #[prop(default="Remove".into(),into)] remove_label: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let class = styles.classes(
        "root",
        &join(&[
            if variant == "contrast" {
                c::pill::ROOT_CONTRAST
            } else {
                c::pill::ROOT_DEFAULT
            },
            c::pill::ROOT,
        ]),
    );
    let mut vars = String::new();
    set(&mut vars, "--pill-height", &size_var("pill-height", &size));
    set(&mut vars, "--pill-fz", &size_var("pill-fz", &size));
    set(&mut vars, "--pill-radius", &crate::radius(&radius));
    view! {<span class=class style=styles.css("root",&vars) data-variant=variant data-size=opt(size)
        data-disabled=move||flag(disabled.get()) data-with-remove=flag(on_remove.is_some())>
        <span class=c::pill::LABEL>{children()}</span>
        {on_remove.map(|f|view!{<CloseButton variant="transparent" disabled=disabled attr:aria-label=remove_label
            styles=Styles::default().class("root",c::pill::REMOVE)
            on:mousedown=move|e|e.prevent_default() on:click=move|ev|{ev.stop_propagation();f.run(());}/>})}
    </span>}
}

#[component]
pub fn Indicator(
    #[prop(default="top-end".into(),into)] position: String,
    #[prop(default = 0.)] offset: f64,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] with_border: bool,
    #[prop(optional)] processing: bool,
    #[prop(optional)] inline: bool,
    #[prop(optional)] z_index: Option<i32>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let (v, h) = position.split_once('-').unwrap_or(("middle", "center"));
    let mut vars = String::new();
    for (key, value) in [
        ("size", length(&size)),
        ("color", crate::color(&color)),
        ("radius", crate::radius(&radius)),
    ] {
        set(&mut vars, &format!("--indicator-{key}"), &value);
    }
    let offset = rem(offset);
    let (x, dx) = match h {
        "start" | "left" => ("left", "-50%"),
        "end" | "right" => ("right", "50%"),
        _ => ("left", "-50%"),
    };
    set(
        &mut vars,
        &format!("--indicator-{x}"),
        if h == "center" { "50%" } else { &offset },
    );
    set(
        &mut vars,
        if v == "bottom" {
            "--indicator-bottom"
        } else {
            "--indicator-top"
        },
        if v == "middle" { "50%" } else { &offset },
    );
    set(&mut vars, "--indicator-translate-x", dx);
    set(
        &mut vars,
        "--indicator-translate-y",
        if v == "bottom" { "50%" } else { "-50%" },
    );
    if let Some(z) = z_index {
        set(&mut vars, "--indicator-z-index", &z.to_string());
    }
    let named = flag(!label.is_empty());
    let class = styles.classes("indicator", c::indicator::INDICATOR);
    view! {<div class=styles.classes("root",c::indicator::ROOT) style=styles.css("root",&vars) data-inline=flag(inline)>
        {move||(!disabled.get()).then(||view!{<div class=class.clone() data-processing=flag(processing)
            data-with-label=named data-with-border=flag(with_border)>{label.clone()}</div>})}
        {children()}
    </div>}
}

#[component]
pub fn Skeleton(
    #[prop(optional, into)] width: String,
    #[prop(optional, into)] height: String,
    #[prop(optional, into)] radius: String,
    #[prop(default=true.into(),into)] visible: Signal<bool>,
    #[prop(default = true)] animate: bool,
    #[prop(optional)] circle: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let mut vars = String::new();
    set(
        &mut vars,
        "--skeleton-width",
        &length(if circle { &height } else { &width }),
    );
    set(&mut vars, "--skeleton-height", &length(&height));
    set(
        &mut vars,
        "--skeleton-radius",
        &if circle {
            "50%".into()
        } else {
            crate::radius(&radius)
        },
    );
    view! {<div class=c::skeleton::ROOT style=vars data-visible=move||flag(visible.get())
    data-animate=flag(animate) data-reduce-motion="true">{children.map(|v|v())}</div>}
}

#[component]
pub fn Image(
    #[prop(into)] src: Signal<String>,
    #[prop(into)] alt: String,
    #[prop(optional, into)] fallback_src: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] fit: String,
    #[prop(optional, into)] width: String,
    #[prop(optional, into)] height: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let failed = RwSignal::new(None::<String>);
    let mut vars = String::new();
    set(&mut vars, "--image-object-fit", &fit);
    set(&mut vars, "--image-radius", &crate::radius(&radius));
    set(&mut vars, "width", &length(&width));
    set(&mut vars, "height", &length(&height));
    view! {<img class=styles.classes("root",c::image::ROOT) style=styles.css("root",&vars) alt=alt
    src=move||{let current=src.get();if !fallback_src.is_empty()&&failed.get().as_ref()==Some(&current){fallback_src.clone()}else{current}}
    on:error=move|_|failed.set(Some(src.get_untracked()))/>}
}

#[component]
pub fn BackgroundImage(
    #[prop(into)] src: String,
    #[prop(optional, into)] radius: String,
    children: Children,
) -> impl IntoView {
    let mut style = String::new();
    set(&mut style, "--bi-radius", &crate::radius(&radius));
    let url = format!("url({})", serde_json::to_string(&src).unwrap());
    view! {<div class=c::background_image::ROOT style=style style:background-image=url>{children()}</div>}
}

#[derive(Clone, Copy)]
struct WithinAvatarGroup;

#[component]
pub fn AvatarGroup(
    #[prop(optional, into)] spacing: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("AvatarGroup");
    let mut vars = String::new();
    set(&mut vars, "--ag-spacing", &crate::spacing(&spacing));
    view! {<div class=styles.classes("group",c::avatar::GROUP) style=styles.css("group",&vars)><Provider value=WithinAvatarGroup>{children()}</Provider></div>}
}

pub fn get_initials_color(name: &str) -> &'static str {
    let palette = [
        "blue", "cyan", "grape", "green", "indigo", "lime", "orange", "pink", "red", "teal",
        "violet",
    ];
    let hash = name
        .encode_utf16()
        .fold(0i32, |v, c| v.wrapping_mul(31).wrapping_add(c as i32));
    palette[hash.unsigned_abs() as usize % palette.len()]
}

const AVATAR_PLACEHOLDER_PATH: &str = "M0.877014 7.49988C0.877014 3.84219 3.84216 0.877045 7.49985 0.877045C11.1575 0.877045 14.1227 3.84219 14.1227 7.49988C14.1227 11.1575 11.1575 14.1227 7.49985 14.1227C3.84216 14.1227 0.877014 11.1575 0.877014 7.49988ZM7.49985 1.82704C4.36683 1.82704 1.82701 4.36686 1.82701 7.49988C1.82701 8.97196 2.38774 10.3131 3.30727 11.3213C4.19074 9.94119 5.73818 9.02499 7.50023 9.02499C9.26206 9.02499 10.8093 9.94097 11.6929 11.3208C12.6121 10.3127 13.1727 8.97172 13.1727 7.49988C13.1727 4.36686 10.6328 1.82704 7.49985 1.82704ZM10.9818 11.9787C10.2839 10.7795 8.9857 9.97499 7.50023 9.97499C6.01458 9.97499 4.71624 10.7797 4.01845 11.9791C4.97952 12.7272 6.18765 13.1727 7.49985 13.1727C8.81227 13.1727 10.0206 12.727 10.9818 11.9787ZM5.14999 6.50487C5.14999 5.207 6.20212 4.15487 7.49999 4.15487C8.79786 4.15487 9.84999 5.207 9.84999 6.50487C9.84999 7.80274 8.79786 8.85487 7.49999 8.85487C6.20212 8.85487 5.14999 7.80274 5.14999 6.50487ZM7.49999 5.10487C6.72679 5.10487 6.09999 5.73167 6.09999 6.50487C6.09999 7.27807 6.72679 7.90487 7.49999 7.90487C8.27319 7.90487 8.89999 7.27807 8.89999 6.50487C8.89999 5.73167 8.27319 5.10487 7.49999 5.10487Z";

#[component]
pub fn Avatar(
    #[prop(optional, into)] src: String,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] alt: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let styles = styles.resolve("Avatar");
    let mut vars = String::new();
    set(&mut vars, "--avatar-size", &size_var("avatar-size", &size));
    set(&mut vars, "--avatar-radius", &crate::radius(&radius));
    let color = if color == "initials" {
        get_initials_color(&name).to_owned()
    } else {
        color
    };
    if !color.is_empty() || !variant.is_empty() {
        vars.push_str(
            &use_theme()
                .variant(
                    if color.is_empty() { "gray" } else { &color },
                    if variant.is_empty() {
                        "light"
                    } else {
                        &variant
                    },
                    None,
                )
                .css("avatar"),
        );
    }
    let initials = name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    let fallback = children.map(|f| f()).unwrap_or_else(|| {
        if initials.is_empty() {
            view! {<svg viewBox="0 0 15 15" fill="none" aria-hidden="true" data-avatar-placeholder-icon="true">
                <path d=AVATAR_PLACEHOLDER_PATH fill="currentColor" fill-rule="evenodd" clip-rule="evenodd"/>
            </svg>}.into_any()
        } else {
            initials.into_any()
        }
    });
    let failed = RwSignal::new(src.is_empty());
    let group = use_context::<WithinAvatarGroup>().is_some();
    let alt = if alt.is_empty() { name } else { alt };
    view! {<div class=styles.classes("root",c::avatar::ROOT) style=styles.css("root",&vars)
        data-size=opt(size) data-variant=opt(variant) data-within-group=flag(group)>
        {(!src.is_empty()).then(||view!{<img class=styles.classes("image",c::avatar::IMAGE) style=styles.css("image","") src=src alt=alt hidden=move||failed.get() on:error=move|_|failed.set(true)/>})}
        <span class=styles.classes("placeholder",c::avatar::PLACEHOLDER) style=styles.css("placeholder","") style:display=move||(!failed.get()).then_some("none")>{fallback}</span>
    </div>}
}

#[derive(Clone, Default)]
struct PersonaContext {
    size: String,
    name: String,
    radius: String,
    styles: Styles,
}

#[component]
pub fn PersonaAvatar(
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] src: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] alt: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = use_context::<PersonaContext>().unwrap_or_default();
    let name = opt(name).unwrap_or(ctx.name);
    let color = if color.is_empty() && !name.is_empty() {
        "initials".into()
    } else {
        color
    };
    let styles = Styles::default()
        .class(
            "root",
            ctx.styles.classes("avatar", "mantine-Persona-avatar"),
        )
        .style("root", ctx.styles.css("avatar", ""));
    let hidden = flag(alt.is_none());
    let size = opt(size).unwrap_or(ctx.size);
    let radius = opt(radius).unwrap_or(ctx.radius);
    let alt = alt.unwrap_or_default();
    if let Some(children) = children {
        view!{<Avatar name src color radius size alt styles attr:aria-hidden=hidden>{children()}</Avatar>}.into_any()
    } else {
        view! {<Avatar name src color radius size alt styles attr:aria-hidden=hidden/>}.into_any()
    }
}

#[component]
pub fn PersonaPresence(
    #[prop(into)] presence: String,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional)] processing: bool,
    #[prop(optional)] out_of_office: bool,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] ring_color: String,
) -> impl IntoView {
    if presence.is_empty() || presence == "none" {
        return ().into_any();
    }
    let ctx = use_context::<PersonaContext>().unwrap_or_default();
    let (status, default_label) = match presence.as_str() {
        "available" => ("available", "Available"),
        "busy" => ("busy", "Busy"),
        "away" => ("away", "Away"),
        "do-not-disturb" => ("do-not-disturb", "Do not disturb"),
        "offline" => ("offline", "Offline"),
        "out-of-office" => ("out-of-office", "Out of office"),
        "blocked" => ("blocked", "Blocked"),
        _ => ("unknown", "Unknown"),
    };
    let variant =
        if !out_of_office && matches!(status, "available" | "busy" | "away" | "do-not-disturb") {
            "filled"
        } else {
            "outline"
        };
    let mut vars = String::new();
    set(&mut vars, "--persona-presence-color", &crate::color(&color));
    set(
        &mut vars,
        "--persona-presence-ring-color",
        &crate::color(&ring_color),
    );
    let glyph = if out_of_office && status != "blocked" {
        "out-of-office"
    } else {
        status
    };
    let glyph = match glyph {
        "do-not-disturb" => Some(
            view! {<rect x="3.5" y="7" width="9" height="2" rx="1" fill="currentColor"/>}
                .into_any(),
        ),
        "blocked" | "out-of-office" => Some(
            view! {<path d=if glyph=="blocked"{"M4.5 11.5 11.5 4.5"}else{"M6 4.5 10 8 6 11.5"}
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>}
            .into_any(),
        ),
        _ => None,
    };
    let label = label.unwrap_or_else(|| {
        if out_of_office && status != "out-of-office" {
            format!("{default_label}, out of office")
        } else {
            default_label.into()
        }
    });
    view!{<span class=ctx.styles.classes("presence",c::persona::PRESENCE) aria-hidden="true" style=ctx.styles.css("presence",&vars)
        data-status=status data-variant=variant data-processing=flag(processing)>
        {glyph.map(|v|view!{<svg viewBox="0 0 16 16" fill="none" aria-hidden="true">{v}</svg>})}
    </span>{opt(label).map(|v|view!{<crate::VisuallyHidden>{v}</crate::VisuallyHidden>})}}.into_any()
}

#[component]
pub fn PersonaText(
    #[prop(default = 1)] level: usize,
    #[prop(optional, into)] title: String,
    children: Children,
) -> impl IntoView {
    let ctx = use_context::<PersonaContext>().unwrap_or_default();
    view! {<div class=ctx.styles.classes("text",c::persona::TEXT) style=ctx.styles.css("text","") data-level=level title=opt(title)>{children()}</div>}
}

#[component]
pub fn Persona(
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] src: String,
    #[prop(optional, into)] secondary: String,
    #[prop(optional, into)] tertiary: String,
    #[prop(optional, into)] quaternary: String,
    #[prop(optional, into)] status: String,
    #[prop(default="md".into(),into)] size: String,
    #[prop(default="after".into(),into)] text_position: String,
    #[prop(default="start".into(),into)] text_alignment: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] processing: bool,
    #[prop(optional)] presence_only: bool,
    #[prop(optional, into)] avatar: Option<ViewFnOnce>,
    #[prop(optional, into)] presence: Option<ViewFnOnce>,
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    use c::persona as css;
    let mut vars = String::new();
    for key in ["gap", "presence-size", "primary-fz", "secondary-fz"] {
        set(
            &mut vars,
            &format!("--persona-{key}"),
            &format!("var(--persona-{key}-{size})"),
        );
    }
    if !radius.is_empty() && radius != "xl" {
        set(&mut vars, "--persona-presence-offset", "0px");
    }
    let styles = styles.resolve("Persona");
    let ctx = PersonaContext {
        name: name.clone(),
        size: size.clone(),
        radius,
        styles: styles.clone(),
    };
    let text = [name, secondary, tertiary, quaternary];
    let has_body = children.is_some() || text.iter().any(|v| !v.is_empty());
    view! {<Provider value=ctx>
        <div class=styles.classes("root",&join(&["mantine-focus-auto",css::ROOT])) style=styles.css("root",&vars)
            data-size=size data-text-position=text_position data-text-alignment=text_alignment data-presence-only=flag(presence_only)>
            {has_body.then(||view!{<div class=styles.classes("body",css::BODY) style=styles.css("body","")>
                {children.map(|c|c()).unwrap_or_else(||text.into_iter().enumerate().filter(|(_,s)|!s.is_empty())
                    .map(|(i,text)|view!{<PersonaText level=i+1 title=text.clone()>{text}</PersonaText>}).collect_view().into_any())}
            </div>})}
            {let presence=presence.map(ViewFnOnce::run).unwrap_or_else(||view!{<PersonaPresence presence=status processing/>}.into_any());
             if presence_only{presence}else{view!{<div class=styles.classes("avatarWrapper",css::AVATAR_WRAPPER) style=styles.css("avatarWrapper","")>
                {avatar.map(ViewFnOnce::run).unwrap_or_else(||view!{<PersonaAvatar src/>}.into_any())}{presence}
             </div>}.into_any()}}
        </div>
    </Provider>}
}

#[component]
pub fn Alert(
    #[prop(optional, into)] title: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] icon: Option<ViewFnOnce>,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(default="Close".into(),into)] close_label: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    use c::alert as css;
    let name = id("alert");
    let title_id = (!title.is_empty()).then(|| format!("{name}-title"));
    let body_id = format!("{name}-body");
    let mut vars = use_theme()
        .variant(
            &color,
            if variant.is_empty() {
                "light"
            } else {
                &variant
            },
            None,
        )
        .css("alert");
    set(&mut vars, "--alert-radius", &crate::radius(&radius));
    let styles = styles.resolve("Alert");
    view! {<div id=name role="alert" class=styles.classes("root",css::ROOT) style=styles.css("root",&vars)
        aria-labelledby=title_id.clone() aria-describedby=body_id.clone() data-variant=opt(variant) data-with-close-button=flag(on_close.is_some())>
        <div class=css::WRAPPER>
            {icon.map(|v|view!{<div class=css::ICON>{v.run()}</div>})}
            <div class=css::BODY>
                {title_id.clone().map(|id|view!{<div class=css::TITLE><span id=id class=css::LABEL>{title}</span></div>})}
                <div class=css::MESSAGE id=body_id.clone()>{children()}</div>
            </div>
            {on_close.map(|f|view!{<CloseButton styles=Styles::default().class("root",css::CLOSE_BUTTON)
                attr:aria-label=close_label on:click=move|_|f.run(())/>})}
        </div>
    </div>}
}

#[component]
pub fn Notification(
    #[prop(optional, into)] title: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] icon: Option<ViewFnOnce>,
    #[prop(optional)] loading: bool,
    #[prop(optional)] with_border: bool,
    #[prop(default = true)] with_close_button: bool,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    use c::notification as css;
    let mut vars = String::new();
    set(&mut vars, "--notification-radius", &crate::radius(&radius));
    set(&mut vars, "--notification-color", &crate::color(&color));
    let with_title = flag(!title.is_empty());
    let with_icon = flag(icon.is_some() || loading);
    view! {<div class=styles.classes("root",css::ROOT) style=styles.css("root",&vars) role="alert"
        data-with-icon=with_icon data-with-border=flag(with_border)>
        {if loading{Some(view!{<Loader size="sm" color styles=Styles::default().class("root",css::LOADER)/>}.into_any())}
            else{icon.map(|i|view!{<div class=css::ICON>{i.run()}</div>}.into_any())}}
        <div class=css::BODY>
            {opt(title).map(|v|view!{<div class=css::TITLE>{v}</div>})}
            <div class=css::DESCRIPTION data-with-title=with_title>{children()}</div>
        </div>
        {on_close.filter(|_|with_close_button).map(|f|view!{<CloseButton styles=Styles::default().class("root",css::CLOSE_BUTTON)
            attr:aria-label="Close" on:click=move|_|f.run(())/>})}
    </div>}
}

#[derive(Clone, Default)]
struct EmptyStateStyles(Styles);

macro_rules! empty_part{
    ($component:ident,$tag:ident,$key:literal,$class:ident)=>{
        #[component]
        pub fn $component(children:Children)->impl IntoView{
            let styles=use_context::<EmptyStateStyles>().unwrap_or_default().0;
            view!{<$tag class=styles.classes($key,c::empty_state::$class) style=styles.css($key,"")>{children()}</$tag>}
        }
    }
}
empty_part!(EmptyStateTitle, div, "title", TITLE);
empty_part!(EmptyStateDescription, p, "description", DESCRIPTION);
empty_part!(EmptyStateIndicator, div, "indicator", INDICATOR);
empty_part!(EmptyStateActions, div, "actions", ACTIONS);

#[component]
pub fn EmptyState(
    #[prop(default="md".into(),into)] size: String,
    #[prop(default="center".into(),into)] align: String,
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] title: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] indicator: Option<ViewFnOnce>,
    #[prop(optional)] children: Option<Children>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    use c::empty_state as css;
    let mut vars = String::new();
    for key in ["indicator-size", "title-fz", "description-fz", "gap"] {
        set(
            &mut vars,
            &format!("--empty-state-{key}"),
            &format!("var(--empty-state-{key}-{size})"),
        );
    }
    let styles = styles.resolve("EmptyState");
    let ctx = EmptyStateStyles(styles.clone());
    let has_body = !title.is_empty() || !description.is_empty() || children.is_some();
    view! {<Provider value=ctx><div class=styles.classes("root",css::ROOT) style=styles.css("root",&vars) data-align=align data-size=size data-variant=opt(variant)>
        {indicator.map(|v|view!{<EmptyStateIndicator>{v.run()}</EmptyStateIndicator>})}
        {has_body.then(||view!{<div class=styles.classes("body",css::BODY) style=styles.css("body","")>
            {opt(title).map(|v|view!{<EmptyStateTitle>{v}</EmptyStateTitle>})}
            {opt(description).map(|v|view!{<EmptyStateDescription>{v}</EmptyStateDescription>})}
            {children.map(|v|v())}
        </div>})}
    </div></Provider>}
}

#[component]
pub fn QRCode(
    #[prop(into)] value: Signal<String>,
    #[prop(default = 160.)] size: f64,
    #[prop(default = 4)] quiet_zone: usize,
    #[prop(default="currentColor".into(),into)] color: String,
    #[prop(default="transparent".into(),into)] background: String,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] logo: String,
    #[prop(default=qrcode::EcLevel::M)] error_correction: qrcode::EcLevel,
) -> impl IntoView {
    let vars = format!(
        "--qr-size:{};--qr-color:{}",
        rem(size),
        crate::color(&color)
    );
    let svg = move || {
        let Ok(code) =
            qrcode::QrCode::with_error_correction_level(value.get().as_bytes(), error_correction)
        else {
            return view! {<span role="alert">"Data too long for QR code"</span>}.into_any();
        };
        let w = code.width();
        let dimension = w + quiet_zone * 2;
        let mut d = String::new();
        for y in 0..w {
            let mut x = 0;
            while x < w {
                if code[(x, y)] == qrcode::Color::Dark {
                    let start = x;
                    while x < w && code[(x, y)] == qrcode::Color::Dark {
                        x += 1;
                    }
                    let _ = write!(
                        d,
                        "M{} {}h{}v1H{}z",
                        start + quiet_zone,
                        y + quiet_zone,
                        x - start,
                        start + quiet_zone
                    );
                } else {
                    x += 1;
                }
            }
        }
        view!{<svg class=c::qr_code::SVG viewBox=format!("0 0 {dimension} {dimension}") shape-rendering="crispEdges">
            <rect width="100%" height="100%" fill=background.clone()/>
            <path d=d fill="var(--qr-color)"/>
        </svg>}.into_any()
    };
    view! {<div class=c::qr_code::ROOT style=vars role="img" aria-label=opt(label)>{svg}
        {opt(logo).map(|src|view!{<img class=c::qr_code::LOGO src=src alt="" width="20%"/>})}
    </div>}
}
