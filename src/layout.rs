use crate::{classes as c, theme::*};
use leptos::{context::Provider, prelude::*};

#[component]
pub fn Box(
    #[prop(optional, into)] padding: String,
    #[prop(optional, into)] margin: String,
    #[prop(optional, into)] width: String,
    #[prop(optional, into)] height: String,
    #[prop(optional, into)] bg: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] size: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let mut style = String::new();
    for (prop, value) in [
        ("padding", spacing(&padding)),
        ("margin", spacing(&margin)),
        ("width", length(&width)),
        ("height", length(&height)),
        ("background", crate::color(&bg)),
        ("color", text_color(&color)),
    ] {
        set(&mut style, prop, &value);
    }
    view! {<div class=styles.classes("root","") style=styles.css("root",&style) data-variant=opt(variant) data-size=opt(size)>{children()}</div>}
}

#[component]
pub fn Stack(
    #[prop(default="md".into(),into)] gap: String,
    #[prop(default="stretch".into(),into)] align: String,
    #[prop(default="flex-start".into(),into)] justify: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Stack");
    let vars = format!(
        "--stack-align:{align};--stack-justify:{justify};--stack-gap:{}",
        spacing(&gap)
    );
    view! {<div class=styles.classes("root",c::stack::ROOT) style=styles.css("root",&vars)>{children()}</div>}
}

#[component]
pub fn Group(
    #[prop(default="md".into(),into)] gap: String,
    #[prop(default="center".into(),into)] align: String,
    #[prop(default="flex-start".into(),into)] justify: String,
    #[prop(default="wrap".into(),into)] wrap: String,
    #[prop(optional)] grow: bool,
    #[prop(default = true)] prevent_grow_overflow: bool,
    #[prop(optional)] styles: Styles,
    children: ChildrenFragment,
) -> impl IntoView {
    let children = children().nodes;
    let count = children.iter().count().max(1);
    let gap = spacing(&gap);
    let mut vars = format!(
        "--group-gap:{gap};--group-align:{align};--group-justify:{justify};--group-wrap:{wrap};"
    );
    if grow && prevent_grow_overflow {
        set(
            &mut vars,
            "--group-child-width",
            &format!("calc(100% / {count} - ({gap} - {gap} / {count}))"),
        );
    }
    let styles = styles.resolve("Group");
    view! {<div class=styles.classes("root",c::group::ROOT) style=styles.css("root",&vars) data-grow=flag(grow)>{children}</div>}
}

#[component]
pub fn Flex(
    #[prop(optional, into)] gap: String,
    #[prop(optional, into)] row_gap: String,
    #[prop(optional, into)] column_gap: String,
    #[prop(optional, into)] align: String,
    #[prop(optional, into)] justify: String,
    #[prop(optional, into)] wrap: String,
    #[prop(optional, into)] direction: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let mut style = String::new();
    for (prop, value) in [
        ("gap", spacing(&gap)),
        ("column-gap", spacing(&column_gap)),
        ("row-gap", spacing(&row_gap)),
        ("align-items", align),
        ("justify-content", justify),
        ("flex-wrap", wrap),
        ("flex-direction", direction),
    ] {
        set(&mut style, prop, &value);
    }
    let styles = styles.resolve("Flex");
    view! {<div class=styles.classes("root",c::flex::ROOT) style=styles.css("root",&style)>{children()}</div>}
}

#[component]
pub fn Center(
    #[prop(optional)] inline: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Center");
    view! {<div class=styles.classes("root",c::center::ROOT) style=styles.css("root","") data-inline=flag(inline)>{children()}</div>}
}

#[component]
pub fn Container(
    #[prop(optional, into)] size: String,
    #[prop(default="block".into(),into)] strategy: String,
    #[prop(optional)] fluid: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let mut css = String::new();
    if !fluid {
        set(
            &mut css,
            "--container-size",
            &size_var("container-size", &size),
        );
    }
    let styles = styles.resolve("Container");
    view! {<div class=styles.classes("root",c::container::ROOT) style=styles.css("root",&css)
    data-strategy=strategy data-fluid=flag(fluid)>{children()}</div>}
}

#[component]
pub fn AspectRatio(#[prop(default = 1.)] ratio: f64, children: Children) -> impl IntoView {
    view! {<div class=c::aspect_ratio::ROOT style:--ar-ratio=ratio.to_string()>{children()}</div>}
}

#[component]
pub fn Space(
    #[prop(optional, into)] width: String,
    #[prop(optional, into)] height: String,
) -> impl IntoView {
    let mut style = String::new();
    for key in ["width", "min-width"] {
        set(&mut style, key, &spacing(&width));
    }
    for key in ["height", "min-height"] {
        set(&mut style, key, &spacing(&height));
    }
    view! {<div style=style></div>}
}

#[component]
pub fn Divider(
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] size: String,
    #[prop(optional)] vertical: bool,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] label_position: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let mut vars = String::new();
    let styles = styles.resolve("Divider");
    set(&mut vars, "--divider-color", &crate::color(&color));
    set(&mut vars, "--divider-border-style", &variant);
    set(
        &mut vars,
        "--divider-size",
        &size_var("divider-size", &size),
    );
    let orientation = if vertical { "vertical" } else { "horizontal" };
    let labeled = !vertical && !label.is_empty();
    view! {<div class=styles.classes("root",c::divider::ROOT) role="separator"
        aria-orientation=orientation data-orientation=orientation style=styles.css("root",&vars) data-with-label=flag(labeled)>
        {labeled.then(||view!{<span class=styles.classes("label",c::divider::LABEL) style=styles.css("label","") data-position=opt(label_position)>{label}</span>})}
    </div>}
}

#[component]
pub fn SimpleGrid(
    #[prop(default = 1)] cols: usize,
    #[prop(default="md".into(),into)] spacing: String,
    #[prop(optional, into)] vertical_spacing: String,
    #[prop(optional, into)] auto_rows: String,
    #[prop(optional, into)] min_col_width: String,
    #[prop(default="auto-fill".into(),into)] auto_cols: String,
    #[prop(optional)] breakpoints: Vec<(u32, usize)>,
    #[prop(optional)] container: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("SimpleGrid");
    let gap = crate::spacing(&spacing);
    let row = if vertical_spacing.is_empty() {
        gap.clone()
    } else {
        crate::spacing(&vertical_spacing)
    };
    let mut vars = format!("--sg-spacing-x:{gap};--sg-spacing-y:{row};");
    set(&mut vars, "--sg-auto-rows", &length(&auto_rows));
    set(&mut vars, "--sg-min-col-width", &length(&min_col_width));
    let selector = id("grid");
    let mut queries = format!(".{selector}{{--sg-cols:{cols}}}");
    let kind = if container {
        "container simple-grid"
    } else {
        "media"
    };
    for (min, cols) in breakpoints {
        queries.push_str(&format!(
            "@{kind} (min-width:{min}px){{.{selector}{{--sg-cols:{cols}}}}}"
        ));
    }
    let grid = view! {<div class=styles.classes("root",&join(&[c::simple_grid::ROOT,&selector])) style=styles.css("root",&vars)
    data-auto-cols=(!min_col_width.is_empty()).then_some(auto_cols)>{children()}</div>};
    let root = if container {
        view! {<div class=c::simple_grid::CONTAINER>{grid}</div>}.into_any()
    } else {
        grid.into_any()
    };
    view! {<style>{queries}</style>{root}}
}

#[derive(Clone, Copy)]
struct GridContext {
    columns: u32,
    grow: bool,
}

#[component]
pub fn Grid(
    #[prop(default = 12)] columns: u32,
    #[prop(optional)] grow: bool,
    #[prop(default="md".into(),into)] gap: String,
    #[prop(optional, into)] column_gap: String,
    #[prop(optional, into)] row_gap: String,
    #[prop(optional, into)] align: String,
    #[prop(optional, into)] justify: String,
    #[prop(optional, into)] overflow: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let ctx = GridContext {
        columns: columns.max(1),
        grow,
    };
    let mut css = String::new();
    set(&mut css, "--grid-gap", &spacing(&gap));
    set(&mut css, "--grid-column-gap", &spacing(&column_gap));
    set(&mut css, "--grid-row-gap", &spacing(&row_gap));
    set(&mut css, "--grid-align", &align);
    set(&mut css, "--grid-justify", &justify);
    set(&mut css, "--grid-overflow", &overflow);
    view! {<div class=styles.classes("root",c::grid::ROOT) style=styles.css("root",&css)>
        <div class=styles.classes("inner",c::grid::INNER) style=styles.css("inner","")><Provider value=ctx>{children()}</Provider></div>
    </div>}
}

#[component]
pub fn GridCol(
    #[prop(optional)] span: Option<u32>,
    #[prop(optional)] offset: u32,
    #[prop(optional)] order: Option<i32>,
    #[prop(optional)] auto: bool,
    #[prop(optional)] content: bool,
    #[prop(optional, into)] align_self: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let GridContext { columns, grow } = expect_context();
    let columns = columns.max(1);
    let span = span.unwrap_or(columns);
    let mut css = String::new();
    let basis = if auto {
        "0rem".into()
    } else if content {
        "auto".into()
    } else {
        format!(
            "calc((100% + var(--grid-column-gap)) * {span} / {columns} - var(--grid-column-gap))"
        )
    };
    set(&mut css, "--col-flex-basis", &basis);
    set(
        &mut css,
        "--col-max-width",
        if grow || auto {
            "100%"
        } else if content {
            "max-content"
        } else {
            &basis
        },
    );
    if grow || auto {
        set(&mut css, "--col-flex-grow", "1");
    }
    if offset > 0 {
        set(
            &mut css,
            "--col-offset",
            &format!("calc((100% + var(--grid-column-gap)) * {offset} / {columns})"),
        );
    }
    if let Some(order) = order {
        set(&mut css, "--col-order", &order.to_string());
    }
    set(&mut css, "--col-align-self", &align_self);
    view! {<div class=styles.classes("col",c::grid::COL) style=styles.css("col",&css)>{children()}</div>}
}

#[component]
pub fn Affix(
    #[prop(optional, into)] top: String,
    #[prop(optional, into)] bottom: String,
    #[prop(optional, into)] left: String,
    #[prop(optional, into)] right: String,
    #[prop(default = 200)] z_index: i32,
    children: Children,
) -> impl IntoView {
    let mut vars = format!("--affix-z-index:{z_index};");
    if [&top, &bottom, &left, &right].iter().all(|v| v.is_empty()) {
        set(&mut vars, "--affix-right", "0");
        set(&mut vars, "--affix-bottom", "0");
    } else {
        for (prop, v) in [
            ("top", top),
            ("bottom", bottom),
            ("left", left),
            ("right", right),
        ] {
            set(&mut vars, &format!("--affix-{prop}"), &spacing(&v));
        }
    }
    view! {<div class=c::affix::ROOT style=vars>{children()}</div>}
}

#[derive(Clone, Copy)]
struct ShellConfig {
    border: bool,
    disabled: bool,
}

#[component]
pub fn AppShell(
    #[prop(optional, into)] header: Signal<String>,
    #[prop(optional, into)] footer: Signal<String>,
    #[prop(optional, into)] navbar: Signal<String>,
    #[prop(optional, into)] aside: Signal<String>,
    #[prop(optional, into)] padding: String,
    #[prop(default="default".into(),into)] layout: String,
    #[prop(default="fixed".into(),into)] mode: String,
    #[prop(default = true)] with_border: bool,
    #[prop(default = 200)] duration: u32,
    #[prop(default = 100)] z_index: i32,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let ctx = ShellConfig {
        border: with_border,
        disabled,
    };
    let base = styles.classes("root", c::app_shell::ROOT);
    let vars = move || {
        let mut style = format!(
            "--app-shell-transition-duration:{duration}ms;--app-shell-transition-timing-function:ease;"
        );
        set(
            &mut style,
            "--app-shell-padding",
            if padding.is_empty() {
                "0rem".into()
            } else {
                spacing(&padding)
            }
            .as_str(),
        );
        for (name, dimension, v) in [
            ("header", "height", header),
            ("footer", "height", footer),
            ("navbar", "width", navbar),
            ("aside", "width", aside),
        ] {
            let size = v.get();
            if !size.is_empty() && !disabled {
                let v = length(&size);
                set(&mut style, &format!("--app-shell-{name}-{dimension}"), &v);
                set(&mut style, &format!("--app-shell-{name}-offset"), &v);
                set(
                    &mut style,
                    &format!("--app-shell-{name}-z-index"),
                    &z_index.to_string(),
                );
            }
        }
        styles.css("root", &style)
    };
    view! {<div class=base style=vars data-layout=layout data-mode=mode data-disabled=flag(disabled)><Provider value=ctx>{children()}</Provider></div>}
}

macro_rules! shell_part {
    ($name:ident,$tag:ident,$key:ident) => {
        #[component]
        pub fn $name(
            #[prop(optional)] with_border: Option<bool>,
            children: Children,
        ) -> impl IntoView {
            let config = expect_context::<ShellConfig>();
            if config.disabled && stringify!($key) != "MAIN" {
                return ().into_any();
            }
            let border = stringify!($key) != "MAIN" && with_border.unwrap_or(config.border);
            view! {<$tag class=c::app_shell::$key data-with-border=flag(border)>{children()}</$tag>}
                .into_any()
        }
    };
}
shell_part!(AppShellHeader, header, HEADER);
shell_part!(AppShellFooter, footer, FOOTER);
shell_part!(AppShellMain, main, MAIN);
shell_part!(AppShellNavbar, nav, NAVBAR);
shell_part!(AppShellAside, aside, ASIDE);

#[component]
pub fn AppShellSection(#[prop(optional)] grow: bool, children: Children) -> impl IntoView {
    view! {<div class=c::app_shell::SECTION data-grow=flag(grow)>{children()}</div>}
}
