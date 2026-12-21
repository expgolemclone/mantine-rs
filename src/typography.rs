use crate::{classes as c, theme::*};
use leptos::{context::Provider, prelude::*};

fn text_vars(size: &str, fz: &str, color: &str, weight: &str) -> String {
    let mut css = String::new();
    set(&mut css, "--text-fz", &font_size(size));
    if matches!(size, "xs" | "sm" | "md" | "lg" | "xl") {
        set(
            &mut css,
            "--text-lh",
            &size_var("mantine-line-height", size),
        );
    }
    set(&mut css, "font-size", &font_size(fz));
    set(&mut css, "color", &text_color(color));
    set(&mut css, "font-weight", weight);
    css
}

#[component]
pub fn Text(
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] font_size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] weight: String,
    #[prop(optional, into)] gradient: String,
    #[prop(optional, into)] truncate: String,
    #[prop(optional, into)] text_wrap: String,
    #[prop(optional)] line_clamp: Option<usize>,
    #[prop(optional)] inline: bool,
    #[prop(optional)] inherit: bool,
    #[prop(optional)] span: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Text");
    let class = styles.classes("root", &join(&["mantine-focus-auto", c::text::ROOT]));
    let mut vars = text_vars(&size, &font_size, &color, &weight);
    if let Some(n) = line_clamp {
        set(&mut vars, "--text-line-clamp", &n.to_string());
    }
    set(&mut vars, "--text-text-wrap", &text_wrap);
    set(&mut vars, "--text-gradient", &gradient);
    let style = styles.css("root", &vars);
    macro_rules! body{
        ($el:ident)=>{view!{
            <$el class=class style=style data-size=opt(size) data-truncate=opt(truncate)
                data-line-clamp=flag(line_clamp.is_some()) data-inline=flag(inline) data-inherit=flag(inherit)
                data-variant=(!gradient.is_empty()).then_some("gradient")>{children()}</$el>
        }.into_any()}
    }
    if span { body!(span) } else { body!(p) }
}

#[component]
pub fn Title(
    #[prop(default = 1)] order: u8,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] text_wrap: String,
    #[prop(optional)] line_clamp: Option<usize>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let order = order.clamp(1, 6);
    let token = if matches!(size.as_str(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6") {
        size.clone()
    } else {
        format!("h{order}")
    };
    let mut css = format!(
        "--title-fw:var(--mantine-{token}-font-weight);--title-lh:var(--mantine-{token}-line-height);"
    );
    let fz = if size.is_empty() || size == token {
        format!("var(--mantine-{token}-font-size)")
    } else {
        font_size(&size)
    };
    set(&mut css, "--title-fz", &fz);
    set(&mut css, "--title-text-wrap", &text_wrap);
    if let Some(n) = line_clamp {
        set(&mut css, "--title-line-clamp", &n.to_string());
    }
    let styles = styles.resolve("Title");
    let class = styles.classes("root", c::title::ROOT);
    let style = styles.css("root", &css);
    macro_rules! h{
        ($el:ident)=>{view!{<$el class=class style=style data-order=order data-line-clamp=flag(line_clamp.is_some())>{children()}</$el>}.into_any()}
    }
    match order {
        1 => h!(h1),
        2 => h!(h2),
        3 => h!(h3),
        4 => h!(h4),
        5 => h!(h5),
        _ => h!(h6),
    }
}

#[component]
pub fn Anchor(
    #[prop(into)] href: String,
    #[prop(default="hover".into(),into)] underline: String,
    #[prop(optional, into)] font_size: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] weight: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Anchor");
    let class = styles.classes(
        "root",
        &join(&["mantine-focus-auto", c::anchor::ROOT, c::text::ROOT]),
    );
    let style = styles.css("root", &text_vars(&size, &font_size, &color, &weight));
    view! {<a class=class style=style data-underline=underline href=href data-size=opt(size)>{children()}</a>}
}

#[component]
pub fn Typography(#[prop(optional)] styles: Styles, children: Children) -> impl IntoView {
    view! {<div class=styles.classes("root",c::typography::ROOT) style=styles.css("root","")>{children()}</div>}
}

#[component]
pub fn VisuallyHidden(children: Children) -> impl IntoView {
    view! {<span class=c::visually_hidden::ROOT>{children()}</span>}
}

#[component]
pub fn Code(
    #[prop(optional)] block: bool,
    #[prop(optional, into)] color: String,
    children: Children,
) -> impl IntoView {
    let mut style = String::new();
    set(&mut style, "--code-bg", &crate::color(&color));
    if block {
        view! {<pre class=c::code::ROOT dir="ltr" style=style data-block="true">{children()}</pre>}
            .into_any()
    } else {
        view! {<code class=c::code::ROOT dir="ltr" style=style>{children()}</code>}.into_any()
    }
}

#[component]
pub fn Kbd(#[prop(optional, into)] size: String, children: Children) -> impl IntoView {
    let mut style = String::new();
    set(&mut style, "--kbd-fz", &size_var("kbd-fz", &size));
    view! {<kbd class=c::kbd::ROOT style=style data-size=opt(size)>{children()}</kbd>}
}

#[component]
pub fn Mark(
    #[prop(default="yellow".into(),into)] color: String,
    children: Children,
) -> impl IntoView {
    let theme = use_theme();
    let mark = |i| {
        if theme.swatch(&color, i).is_some() {
            format!("var(--mantine-color-{color}-{i})")
        } else {
            theme.resolve_color(&color)
        }
    };
    let vars = format!("--mark-bg-dark:{};--mark-bg-light:{}", mark(5), mark(2));
    view! {<mark class=c::mark::ROOT style=vars>{children()}</mark>}
}

/// Left-to-right, longest-first matches with byte offsets in the original text.
pub fn highlight_ranges(text: &str, keywords: &[String]) -> Vec<std::ops::Range<usize>> {
    let mut keys: Vec<_> = keywords
        .iter()
        .filter(|k| !k.is_empty())
        .map(|k| k.to_lowercase())
        .collect();
    keys.sort_by_key(|k| std::cmp::Reverse(k.len()));
    let mut ranges = Vec::new();
    let mut next = 0;
    for (i, _) in text.char_indices() {
        if i < next {
            continue;
        }
        for key in &keys {
            let mut matched = 0;
            for (offset, c) in text[i..].char_indices() {
                let mut valid = true;
                for lc in c.to_lowercase() {
                    if !key[matched..].starts_with(lc) {
                        valid = false;
                        break;
                    }
                    matched += lc.len_utf8();
                }
                if !valid {
                    break;
                }
                if matched == key.len() {
                    next = i + offset + c.len_utf8();
                    ranges.push(i..next);
                    break;
                }
            }
            if next > i {
                break;
            }
        }
    }
    ranges
}

#[component]
pub fn Highlight(
    #[prop(into)] text: Signal<String>,
    #[prop(into)] highlight: Signal<Vec<String>>,
    #[prop(default="yellow".into(),into)] color: String,
    #[prop(optional, into)] size: String,
) -> impl IntoView {
    let chunks = move || {
        let text = text.get();
        let mut chunks = vec![];
        let mut start = 0;
        for range in highlight_ranges(&text, &highlight.get()) {
            if start < range.start {
                let before = text[start..range.start].to_string();
                chunks.push(view! {<span>{before}</span>}.into_any());
            }
            let value = text[range.clone()].to_string();
            let key = value.clone();
            chunks.push(
                view! {<Mark color=color.clone() attr:data-highlight=key>{value}</Mark>}.into_any(),
            );
            start = range.end;
        }
        if start < text.len() {
            chunks.push(view! {<span>{text[start..].to_string()}</span>}.into_any());
        }
        chunks
    };
    view! {<Text size styles=Styles::default().class("root","mantine-Highlight-root")>{chunks}</Text>}
}

#[component]
pub fn Blockquote(
    #[prop(optional, into)] cite: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] icon: Option<ViewFnOnce>,
    #[prop(default = 48.)] icon_size: f64,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let theme = use_theme();
    let name = if color.is_empty() {
        &theme.primary_color
    } else {
        &color
    };
    let bg = |i, amount| alpha(theme.swatch(name, i).unwrap_or(name), amount);
    let mut vars = format!(
        "--bq-bg-light:{};--bq-bg-dark:{};--bq-bd:{};--bq-icon-size:{};",
        bg(6, 0.07),
        bg(8, 0.06),
        theme.resolve_color(name),
        rem(icon_size)
    );
    set(
        &mut vars,
        "--bq-radius",
        &if radius.is_empty() {
            "var(--mantine-radius-default)".into()
        } else {
            crate::radius(&radius)
        },
    );
    view! {<blockquote class=styles.classes("root",c::blockquote::ROOT) style=styles.css("root",&vars)>
        {icon.map(|v|view!{<div class=c::blockquote::ICON>{v.run()}</div>})}
        {children()}
        {opt(cite).map(|v|view!{<cite class=c::blockquote::CITE>{v}</cite>})}
    </blockquote>}
}

#[derive(Clone, Default)]
struct ListConfig {
    centered: bool,
    icon: Option<ViewFn>,
}

#[component]
pub fn List(
    #[prop(optional)] ordered: bool,
    #[prop(optional)] with_padding: bool,
    #[prop(optional)] centered: bool,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] spacing: String,
    #[prop(optional, into)] list_style_type: String,
    #[prop(optional, into)] icon: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let mut style = String::new();
    set(&mut style, "--list-spacing", &crate::spacing(&spacing));
    set(&mut style, "--list-fz", &font_size(&size));
    set(
        &mut style,
        "--list-lh",
        &size_var("mantine-line-height", &size),
    );
    set(&mut style, "list-style-type", &list_style_type);
    let kind = if icon.is_some() {
        Some("none".into())
    } else {
        opt(list_style_type)
    };
    let content = view! {<Provider value=ListConfig{centered,icon}>{children()}</Provider>};
    if ordered {
        view!{<ol class=c::list::ROOT data-type=kind style=style data-with-padding=flag(with_padding)>{content}</ol>}.into_any()
    } else {
        view!{<ul class=c::list::ROOT data-type=kind style=style data-with-padding=flag(with_padding)>{content}</ul>}.into_any()
    }
}

#[component]
pub fn ListItem(#[prop(optional, into)] icon: Option<ViewFn>, children: Children) -> impl IntoView {
    let parent = use_context::<ListConfig>().unwrap_or_default();
    let icon = icon.or(parent.icon);
    let has = flag(icon.is_some());
    view! {<li class=c::list::ITEM data-centered=flag(parent.centered) data-with-icon=has>
        <div class=c::list::ITEM_WRAPPER>{icon.map(|v|view!{<span class=c::list::ITEM_ICON>{v.run()}</span>})}
            <span class="mantine-List-itemLabel">{children()}</span>
        </div>
    </li>}
}

#[component]
pub fn Breadcrumbs(
    #[prop(default="/".into(),into)] separator: String,
    #[prop(optional, into)] separator_margin: String,
    children: ChildrenFragment,
) -> impl IntoView {
    let mut style = String::new();
    set(
        &mut style,
        "--bc-separator-margin",
        &spacing(&separator_margin),
    );
    let items=children().nodes.into_iter().enumerate().map(|(i,child)|view!{
        {(i>0).then(||view!{<div class=c::breadcrumbs::SEPARATOR aria-hidden="true">{separator.clone()}</div>})}
        <div class=c::breadcrumbs::BREADCRUMB>{child}</div>
    }).collect_view();
    view! {<div class=c::breadcrumbs::ROOT style=style>{items}</div>}
}

#[derive(Clone, Debug)]
pub struct NumberFormat {
    pub decimal_scale: Option<usize>,
    pub fixed_decimal_scale: bool,
    pub decimal_separator: char,
    pub thousands_separator: Option<char>,
    pub prefix: String,
    pub suffix: String,
    pub allow_negative: bool,
}
impl Default for NumberFormat {
    fn default() -> Self {
        Self {
            decimal_scale: None,
            fixed_decimal_scale: false,
            decimal_separator: '.',
            thousands_separator: None,
            prefix: String::new(),
            suffix: String::new(),
            allow_negative: true,
        }
    }
}
impl NumberFormat {
    pub fn format(&self, value: f64) -> String {
        let sign = if value < 0. && self.allow_negative {
            "-"
        } else {
            ""
        };
        let raw = match self.decimal_scale {
            Some(scale) => format!("{:.*}", scale, value.abs()),
            None => value.abs().to_string(),
        };
        let (whole, fraction) = raw.split_once('.').unwrap_or((&raw, ""));
        let fraction = if self.fixed_decimal_scale {
            fraction
        } else {
            fraction.trim_end_matches('0')
        };
        let mut out = format!("{sign}{}", self.prefix);
        for (i, c) in whole.chars().enumerate() {
            if let Some(sep) = self.thousands_separator
                && i != 0
                && (whole.len() - i).is_multiple_of(3)
            {
                out.push(sep);
            }
            out.push(c);
        }
        if !fraction.is_empty() {
            out.push(self.decimal_separator);
            out.push_str(fraction);
        }
        out.push_str(&self.suffix);
        out
    }

    pub fn parse(&self, text: &str) -> Option<f64> {
        let text = text.trim();
        let negative = text.starts_with('-') && self.allow_negative;
        let mut text = text.strip_prefix('-').unwrap_or(text);
        text = text.strip_prefix(&self.prefix).unwrap_or(text);
        text = text.strip_suffix(&self.suffix).unwrap_or(text);
        let mut cleaned = text
            .chars()
            .filter(|c| Some(*c) != self.thousands_separator)
            .collect::<String>();
        if self.decimal_separator != '.' {
            cleaned = cleaned.replace(self.decimal_separator, ".");
        }
        let number = cleaned.parse::<f64>().ok().filter(|v| v.is_finite())?;
        Some(if negative {
            -number.abs()
        } else if self.allow_negative {
            number
        } else {
            number.abs()
        })
    }
}

#[component]
pub fn NumberFormatter(
    #[prop(into)] value: Signal<f64>,
    #[prop(optional)] format: NumberFormat,
) -> impl IntoView {
    view! {<span>{move||format.format(value.get())}</span>}
}
