use crate::classes::COLORS;
use leptos::{context::Provider, prelude::*};
use std::{collections::BTreeMap, fmt::Write, sync::Arc};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorScheme {
    #[default]
    Light,
    Dark,
    Auto,
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub primary_color: String,
    pub default_radius: String,
    pub font_family: Option<String>,
    pub cursor_type: String,
    pub auto_contrast: bool,
    pub luminance_threshold: f32,
    pub respect_reduced_motion: bool,
    pub colors: BTreeMap<String, [String; 10]>,
    pub variables: BTreeMap<String, String>,
    pub components: BTreeMap<String, Styles>,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            primary_color: "blue".into(),
            default_radius: "md".into(),
            font_family: None,
            cursor_type: "default".into(),
            auto_contrast: false,
            luminance_threshold: 0.3,
            respect_reduced_motion: false,
            colors: BTreeMap::new(),
            variables: BTreeMap::new(),
            components: BTreeMap::new(),
        }
    }
}

impl Theme {
    pub fn css(&self, selector: &str) -> String {
        let mut vars = String::new();
        if self.default_radius != "md" {
            set(
                &mut vars,
                "--mantine-radius-default",
                &radius(&self.default_radius),
            );
        }
        if let Some(font) = &self.font_family {
            set(&mut vars, "--mantine-font-family", font);
            set(&mut vars, "--mantine-font-family-headings", font);
        }
        if self.cursor_type != "default" {
            set(&mut vars, "--mantine-cursor-type", &self.cursor_type);
        }
        if self.primary_color != "blue" {
            for suffix in [
                "0",
                "1",
                "2",
                "3",
                "4",
                "5",
                "6",
                "7",
                "8",
                "9",
                "filled",
                "filled-hover",
                "light",
                "light-hover",
                "light-color",
            ] {
                set(
                    &mut vars,
                    &format!("--mantine-primary-color-{suffix}"),
                    &palette(&self.primary_color, suffix),
                );
            }
        }
        for (name, scale) in &self.colors {
            for (i, value) in scale.iter().enumerate() {
                set(&mut vars, &format!("--mantine-color-{name}-{i}"), value);
            }
        }
        for (key, value) in &self.variables {
            set(&mut vars, key, value);
        }
        let mut css = String::new();
        if !vars.is_empty() {
            let _ = write!(css, "{selector}{{{vars}}}");
        }
        if self.colors.is_empty() && self.primary_color == "blue" && !self.auto_contrast {
            return css;
        }
        for (scheme, main, text) in [("light", 6, 6), ("dark", 8, 4)] {
            let dark = scheme == "dark";
            let _ = write!(css, "{selector}[data-mantine-color-scheme={scheme}]{{");
            if self.primary_color != "blue" {
                set(
                    &mut css,
                    "--mantine-color-anchor",
                    &palette(&self.primary_color, text),
                );
            }
            if self.auto_contrast
                && let Some(color) = self.swatch(&self.primary_color, main)
            {
                set(
                    &mut css,
                    "--mantine-primary-color-contrast",
                    &self.contrast(color),
                );
            }
            for (name, scale) in &self.colors {
                let mut add = |key: &str, value: String| {
                    set(&mut css, &format!("--mantine-color-{name}-{key}"), &value);
                };
                add("filled", palette(name, main));
                add("filled-hover", palette(name, main + 1));
                add(
                    "text",
                    if dark {
                        palette(name, text)
                    } else {
                        palette(name, "filled")
                    },
                );
                add(
                    "light",
                    if dark {
                        darken(&scale[9], 0.5)
                    } else {
                        palette(name, 1)
                    },
                );
                add(
                    "light-hover",
                    if dark {
                        darken(&scale[9], 0.3)
                    } else {
                        palette(name, 2)
                    },
                );
                add("light-color", palette(name, if dark { 0 } else { 9 }));
                add("outline", palette(name, text));
                add("outline-hover", alpha(&scale[text], 0.05));
            }
            css.push('}');
        }
        css
    }

    pub(crate) fn swatch<'a>(&'a self, name: &str, shade: usize) -> Option<&'a str> {
        self.colors
            .get(name)
            .and_then(|s| s.get(shade))
            .map(String::as_str)
            .or_else(|| {
                COLORS
                    .iter()
                    .find(|(n, _)| *n == name)
                    .and_then(|(_, s)| s.get(shade).copied())
            })
    }

    pub(crate) fn contrast(&self, color: &str) -> String {
        let (name, shade) = split_shade(color);
        let value = self.swatch(name, shade.unwrap_or(6)).unwrap_or(color);
        let luminance = if let Some(oklch) = value.strip_prefix("oklch(") {
            oklch
                .split_once('%')
                .and_then(|(lightness, _)| lightness.trim().parse::<f32>().ok())
                .unwrap_or_default()
                / 100.
        } else if value == "white" {
            1.
        } else if let Some(color) = crate::parse_color(value) {
            let [r, g, b] = color.rgb().map(|c| {
                let v = f32::from(c) / 255.;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            });
            r * 0.2126 + g * 0.7152 + b * 0.0722
        } else {
            0.
        };
        color_var(if luminance > self.luminance_threshold {
            "black"
        } else {
            "white"
        })
    }

    pub fn resolve_color(&self, color: &str) -> String {
        self.color_token(color, "filled")
    }

    fn color_token(&self, color: &str, unshaded: &str) -> String {
        let (name, shade) = split_shade(color);
        if self.swatch(name, 0).is_some() {
            if let Some(shade) = shade {
                palette(name, shade)
            } else {
                palette(name, unshaded)
            }
        } else if matches!(
            color,
            "dimmed"
                | "bright"
                | "white"
                | "black"
                | "text"
                | "body"
                | "placeholder"
                | "default"
                | "error"
        ) {
            color_var(color)
        } else {
            color.to_string()
        }
    }

    pub fn variant(
        &self,
        color: &str,
        variant: &str,
        auto_contrast: Option<bool>,
    ) -> VariantColors {
        let color = if color.is_empty() {
            &self.primary_color
        } else {
            color
        };
        let (name, shade) = split_shade(color);
        let swatch = self.swatch(name, shade.unwrap_or(6));
        let plain = shade.is_none() && swatch.is_some();
        let parsed = self.resolve_color(color);
        let raw = swatch.unwrap_or(color);
        let outline = if plain {
            palette(name, "outline")
        } else {
            parsed.clone()
        };
        let transparent = || "transparent".to_string();
        let light = || {
            if plain {
                palette(name, "light-hover")
            } else {
                alpha(raw, 0.12)
            }
        };
        let subtle = || {
            if plain {
                palette(name, "light-color")
            } else if let Some(i) = shade.filter(|_| swatch.is_some()) {
                palette(name, i.min(6))
            } else {
                parsed.clone()
            }
        };
        let white = || color_var("white");
        let border = |c: &str| format!("calc(0.0625rem * var(--mantine-scale)) solid {c}");
        let (background, hover, foreground, bd) = match variant {
            "none" => (
                transparent(),
                transparent(),
                "inherit".into(),
                "none".into(),
            ),
            "default" => (
                color_var("default"),
                color_var("default-hover"),
                color_var("default-color"),
                border(&color_var("default-border")),
            ),
            "white" => (
                white(),
                "rgb(252,252,252)".into(),
                parsed,
                border("transparent"),
            ),
            "outline" => (
                transparent(),
                if plain {
                    palette(name, "outline-hover")
                } else {
                    alpha(raw, 0.05)
                },
                outline.clone(),
                border(&outline),
            ),
            "light" => (
                if plain {
                    palette(name, "light")
                } else if swatch.is_some() {
                    raw.to_string()
                } else {
                    alpha(raw, 0.1)
                },
                if !plain && swatch.is_some() {
                    darken(raw, 0.1)
                } else {
                    light()
                },
                if swatch.is_some() {
                    palette(name, "light-color")
                } else {
                    parsed
                },
                border("transparent"),
            ),
            "subtle" => (transparent(), light(), subtle(), border("transparent")),
            "transparent" => (
                transparent(),
                transparent(),
                subtle(),
                border("transparent"),
            ),
            "gradient" => {
                let bg = format!(
                    "linear-gradient(45deg, {} 0%, {} 100%)",
                    palette("blue", "filled"),
                    palette("cyan", "filled")
                );
                (bg.clone(), bg, white(), "none".into())
            }
            _ => {
                let hover = if plain {
                    palette(name, "filled-hover")
                } else if let Some(i) = shade.filter(|_| swatch.is_some()) {
                    palette(name, if i == 9 { 8 } else { i + 1 })
                } else {
                    darken(color, 0.1)
                };
                (
                    parsed,
                    hover,
                    if auto_contrast.unwrap_or(self.auto_contrast) {
                        self.contrast(color)
                    } else {
                        white()
                    },
                    border("transparent"),
                )
            }
        };
        VariantColors {
            background,
            hover,
            color: foreground,
            border: bd,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VariantColors {
    pub background: String,
    pub hover: String,
    pub color: String,
    pub border: String,
}

impl VariantColors {
    pub fn css(&self, prefix: &str) -> String {
        format!(
            "--{prefix}-bg:{};--{prefix}-hover:{};--{prefix}-color:{};--{prefix}-bd:{};",
            self.background, self.hover, self.color, self.border
        )
    }
}

#[derive(Debug, Default, Clone)]
pub struct Styles {
    pub class_names: BTreeMap<String, String>,
    pub styles: BTreeMap<String, String>,
    pub unstyled: bool,
}

impl Styles {
    pub fn class(mut self, selector: &str, class: impl Into<String>) -> Self {
        self.class_names.insert(selector.to_string(), class.into());
        self
    }
    pub fn style(mut self, selector: &str, style: impl Into<String>) -> Self {
        self.styles.insert(selector.to_string(), style.into());
        self
    }
    pub fn var(self, name: &str, value: &str) -> Self {
        let mut styles = self;
        set(styles.styles.entry("root".into()).or_default(), name, value);
        styles
    }
    pub fn classes(&self, part: &str, base: &str) -> String {
        join(&[
            if self.unstyled { "" } else { base },
            self.class_names.get(part).map_or("", String::as_str),
        ])
    }
    pub fn css(&self, part: &str, base: &str) -> String {
        let mut result = if self.unstyled {
            String::new()
        } else {
            base.to_string()
        };
        if let Some(extra) = self.styles.get(part) {
            if !result.ends_with(';') && !result.is_empty() {
                result.push(';')
            }
            result.push_str(extra);
        }
        result
    }
    pub(crate) fn inherit(mut self, defaults: &Self) -> Self {
        for (key, value) in &defaults.class_names {
            let extra = self.class_names.entry(key.clone()).or_default();
            *extra = join(&[value, extra]);
        }
        self.inherit_styles(defaults);
        self
    }
    fn inherit_styles(&mut self, defaults: &Self) {
        for (key, value) in &defaults.styles {
            let extra = self.styles.entry(key.clone()).or_default();
            *extra = format!("{value};{extra}");
        }
        self.unstyled |= defaults.unstyled;
    }
    pub fn resolve(mut self, name: &str) -> Self {
        self.unstyled |= use_context::<Headless>().is_some();
        match use_theme().components.get(name) {
            Some(defaults) => self.inherit(defaults),
            None => self,
        }
    }
}

pub fn use_theme() -> Arc<Theme> {
    use_context::<Arc<Theme>>().unwrap_or_default()
}

#[derive(Clone, Copy)]
struct ComputedScheme(RwSignal<ColorScheme>);
pub fn use_computed_color_scheme() -> Signal<ColorScheme> {
    use_context::<ComputedScheme>().map_or_else(|| ColorScheme::Light.into(), |ctx| ctx.0.into())
}

#[component]
pub fn MantineProvider(
    #[prop(optional)] theme: Theme,
    #[prop(optional, into)] color_scheme: Signal<ColorScheme>,
    children: Children,
) -> impl IntoView {
    let css = theme.css(":root");
    let respect = theme.respect_reduced_motion;
    let media = window()
        .match_media("(prefers-color-scheme: dark)")
        .unwrap()
        .unwrap();
    let resolve = |scheme: ColorScheme, dark: bool| {
        if scheme == ColorScheme::Auto {
            if dark {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            }
        } else {
            scheme
        }
    };
    let computed = RwSignal::new(resolve(color_scheme.get_untracked(), media.matches()));
    Effect::new(move |_| {
        let scheme = color_scheme.get();
        let root = document().document_element().unwrap();
        let apply = move |dark: bool| {
            let next = resolve(scheme, dark);
            if computed.get_untracked() != next {
                computed.set(next);
            }
            let dark = next == ColorScheme::Dark;
            let _ = root.set_attribute(
                "data-mantine-color-scheme",
                if dark { "dark" } else { "light" },
            );
            let _ = root.toggle_attribute_with_force("data-respect-reduced-motion", respect);
        };
        apply(media.matches());
        if scheme == ColorScheme::Auto {
            let listener = gloo_events::EventListener::new(&media, "change", move |e| {
                apply(event_target::<web_sys::MediaQueryList>(e).matches());
            });
            StoredValue::new_local(listener);
        }
    });
    view! { {(!css.is_empty()).then(||view!{<style>{css}</style>})} <Provider value=Arc::new(theme)>{
        provide_context(ComputedScheme(computed));
        #[cfg(feature="nprogress")]
        provide_context(crate::create_nprogress());
        #[cfg(feature="notifications")]
        provide_context(crate::create_notifications_store());
        #[cfg(feature="spotlight")]
        provide_context(crate::create_spotlight());
        #[cfg(feature="lightbox")]
        provide_context(crate::create_lightbox());
        children()
    }</Provider> }
}

#[derive(Clone, Copy)]
struct Headless;
pub fn use_mantine_theme() -> Arc<Theme> {
    use_theme()
}

#[component]
pub fn MantineThemeProvider(
    theme: Theme,
    #[prop(default = true)] inherit: bool,
    children: Children,
) -> impl IntoView {
    let mut theme = theme;
    if inherit {
        let parent = use_theme();
        let base = Theme::default();
        if theme.primary_color == base.primary_color {
            theme.primary_color = parent.primary_color.clone();
        }
        if theme.default_radius == base.default_radius {
            theme.default_radius = parent.default_radius.clone();
        }
        if theme.font_family.is_none() {
            theme.font_family = parent.font_family.clone();
        }
        if theme.cursor_type == base.cursor_type {
            theme.cursor_type = parent.cursor_type.clone();
        }
        theme.auto_contrast |= parent.auto_contrast;
        theme.respect_reduced_motion |= parent.respect_reduced_motion;
        if theme.luminance_threshold == base.luminance_threshold {
            theme.luminance_threshold = parent.luminance_threshold;
        }
        for (name, value) in &parent.colors {
            theme
                .colors
                .entry(name.clone())
                .or_insert_with(|| value.clone());
        }
        for (name, value) in &parent.variables {
            theme
                .variables
                .entry(name.clone())
                .or_insert_with(|| value.clone());
        }
        for (name, defaults) in &parent.components {
            let component = theme.components.entry(name.clone()).or_default();
            component.inherit_styles(defaults);
            for (part, class) in &defaults.class_names {
                component
                    .class_names
                    .entry(part.clone())
                    .or_insert_with(|| class.clone());
            }
        }
    }
    view! {<Provider value=Arc::new(theme)>{children()}</Provider>}
}

#[component]
pub fn HeadlessMantineProvider(
    #[prop(optional)] theme: Theme,
    children: Children,
) -> impl IntoView {
    view! {<Provider value=Headless><MantineThemeProvider theme>{children()}</MantineThemeProvider></Provider>}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Direction {
    #[default]
    Ltr,
    Rtl,
}
impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }
}
pub fn use_direction() -> RwSignal<Direction> {
    use_context().unwrap_or_else(|| RwSignal::new(Direction::Ltr))
}
#[component]
pub fn DirectionProvider(
    #[prop(optional)] direction: Option<RwSignal<Direction>>,
    #[prop(optional)] initial_direction: Direction,
    #[prop(default = true)] detect_direction: bool,
    children: Children,
) -> impl IntoView {
    let direction = direction.unwrap_or_else(|| {
        let rtl = detect_direction
            && document()
                .document_element()
                .and_then(|root| root.get_attribute("dir"))
                .as_deref()
                == Some("rtl");
        RwSignal::new(if rtl {
            Direction::Rtl
        } else {
            initial_direction
        })
    });
    Effect::new(move |_| {
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("dir", direction.get().as_str());
        }
    });
    view! {<Provider value=direction>{children()}</Provider>}
}

#[component]
pub fn InlineStyles(
    #[prop(into)] selector: String,
    #[prop(optional, into)] styles: String,
    #[prop(optional)] media: Vec<(String, String)>,
    #[prop(optional)] container: Vec<(String, String)>,
    #[prop(optional, into)] nonce: String,
) -> impl IntoView {
    let mut css = format!("{selector}{{{styles}}}");
    for (directive, rules) in [("media", media), ("container", container)] {
        for (query, body) in rules {
            let _ = write!(css, "@{directive} {query}{{{selector}{{{body}}}}}");
        }
    }
    view! {<style nonce=opt(nonce)>{css}</style>}
}

#[component]
pub fn ColorSchemeScript(
    #[prop(optional)] default_color_scheme: ColorScheme,
    #[prop(optional)] force_color_scheme: Option<ColorScheme>,
    #[prop(default="mantine-color-scheme-value".into(),into)] local_storage_key: String,
    #[prop(optional, into)] nonce: String,
) -> impl IntoView {
    let fallback = match force_color_scheme.unwrap_or(default_color_scheme) {
        ColorScheme::Auto => "auto",
        ColorScheme::Light => "light",
        ColorScheme::Dark => "dark",
    };
    let lookup = if force_color_scheme.is_some() {
        String::new()
    } else {
        let key = serde_json::to_string(&local_storage_key)
            .unwrap()
            .replace('<', "\\u003c");
        format!(
            "try{{const v=localStorage.getItem({key});if(['auto','light','dark'].includes(v))s=v}}catch{{}}"
        )
    };
    let code = format!(
        "(()=>{{let s='{fallback}';{lookup}if(s==='auto')s=matchMedia('(prefers-color-scheme: dark)').matches?'dark':'light';document.documentElement.setAttribute('data-mantine-color-scheme',s)}})()"
    );
    view! {<script nonce=opt(nonce)>{code}</script>}
}

pub(crate) fn set(buf: &mut String, key: &str, value: &str) {
    if !value.is_empty() {
        if !buf.ends_with(';') && !buf.ends_with('{') && !buf.is_empty() {
            buf.push(';');
        }
        let _ = write!(buf, "{key}:{value};");
    }
}
pub(crate) fn join(parts: &[&str]) -> String {
    parts
        .iter()
        .copied()
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
pub(crate) fn flag(on: bool) -> Option<&'static str> {
    on.then_some("true")
}
pub(crate) fn opt(value: String) -> Option<String> {
    (!value.is_empty()).then_some(value)
}
pub(crate) fn id(prefix: &str) -> String {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    format!("mantine-{prefix}-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

fn split_shade(color: &str) -> (&str, Option<usize>) {
    match color.split_once('.') {
        Some((name, s)) if s.len() == 1 && s.as_bytes()[0].is_ascii_digit() => {
            (name, Some((s.as_bytes()[0] - b'0') as usize))
        }
        _ => (color, None),
    }
}
fn palette(name: &str, suffix: impl std::fmt::Display) -> String {
    format!("var(--mantine-color-{name}-{suffix})")
}
fn color_var(name: &str) -> String {
    format!("var(--mantine-color-{name})")
}
pub fn color(value: &str) -> String {
    use_theme().resolve_color(value)
}
pub(crate) fn text_color(value: &str) -> String {
    use_theme().color_token(value, "text")
}
pub fn rem(value: f64) -> String {
    format!("calc({}rem * var(--mantine-scale))", value / 16.)
}
pub fn length(value: &str) -> String {
    value
        .strip_suffix("px")
        .unwrap_or(value)
        .parse::<f64>()
        .map(rem)
        .unwrap_or_else(|_| value.into())
}
pub fn size_var(prefix: &str, size: &str) -> String {
    if matches!(
        size.rsplit('-').next(),
        Some("xs" | "sm" | "md" | "lg" | "xl")
    ) {
        format!("var(--{prefix}-{size})")
    } else {
        length(size)
    }
}
pub fn radius(size: &str) -> String {
    size_var("mantine-radius", size)
}
pub fn spacing(size: &str) -> String {
    size_var("mantine-spacing", size)
}
pub fn font_size(size: &str) -> String {
    size_var("mantine-font-size", size)
}

pub(crate) fn parse_hex(value: &str) -> Option<[u8; 3]> {
    let hex = value.strip_prefix('#')?;
    if !hex.is_ascii() {
        return None;
    }
    let channel = |v| u8::from_str_radix(v, 16).ok();
    match hex.len() {
        3 | 4 => Some([
            channel(&hex[0..1])? * 17,
            channel(&hex[1..2])? * 17,
            channel(&hex[2..3])? * 17,
        ]),
        6 | 8 => Some([
            channel(&hex[0..2])?,
            channel(&hex[2..4])?,
            channel(&hex[4..6])?,
        ]),
        _ => None,
    }
}
pub fn alpha(value: &str, amount: f32) -> String {
    if let Some([r, g, b]) = parse_hex(value) {
        format!("rgba({r},{g},{b},{amount})")
    } else {
        format!(
            "color-mix(in srgb, {value} {}%, transparent)",
            amount * 100.
        )
    }
}
pub fn darken(value: &str, amount: f32) -> String {
    if let Some(rgb) = parse_hex(value) {
        let [r, g, b] = rgb.map(|v| (v as f32 * (1. - amount)).round() as u8);
        format!("rgb({r},{g},{b})")
    } else {
        format!("color-mix(in srgb, {value}, black {}%)", amount * 100.)
    }
}
