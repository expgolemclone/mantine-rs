use crate::{ColorScheme, use_computed_color_scheme};
use js_sys::{Function, Object, Reflect};
use leptos::{context::Provider, prelude::*};
use std::{collections::HashSet, future::Future, pin::Pin};
use wasm_bindgen::{JsCast, JsValue};

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct CodeToken {
    pub text: String,
    pub class: String,
    pub style: String,
}
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct HighlightedCode {
    pub tokens: Vec<CodeToken>,
    pub class: String,
    pub style: String,
}
#[derive(Clone, Debug)]
pub struct HighlightRequest {
    pub code: String,
    pub language: String,
    pub color_scheme: ColorScheme,
}
type Load = Pin<Box<dyn Future<Output = bool>>>;
#[derive(Clone, Copy)]
pub struct CodeHighlightAdapter {
    render: Callback<HighlightRequest, Option<HighlightedCode>>,
    loader: Option<Callback<String, Load>>,
    pending: StoredValue<HashSet<String>>,
    loaded: RwSignal<HashSet<String>>,
}
impl CodeHighlightAdapter {
    pub fn new(
        highlight: impl Fn(HighlightRequest) -> Option<HighlightedCode> + Send + Sync + 'static,
    ) -> Self {
        Self {
            render: Callback::new(highlight),
            loader: None,
            pending: StoredValue::new(HashSet::new()),
            loaded: RwSignal::new(HashSet::new()),
        }
    }
    pub fn with_language_loader<F, Fut>(mut self, loader: F) -> Self
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = bool> + 'static,
    {
        self.loader = Some(Callback::new(move |language| {
            Box::pin(loader(language)) as Load
        }));
        self
    }
    pub fn load_language(self, language: &str) {
        let Some(load) = self.loader else {
            return;
        };
        if language.is_empty()
            || self.loaded.with_untracked(|s| s.contains(language))
            || self.pending.with_value(|p| p.contains(language))
        {
            return;
        }
        let key = language.to_owned();
        self.pending.update_value(|s| {
            s.insert(key.clone());
        });
        let task = load.run(key.clone());
        wasm_bindgen_futures::spawn_local(async move {
            let ok = task.await;
            self.pending.try_update_value(|p| {
                p.remove(&key);
            });
            if ok {
                self.loaded.try_update(|s| {
                    s.insert(key);
                });
            }
        });
    }
    pub fn highlight(self, request: HighlightRequest) -> Option<HighlightedCode> {
        if self.loader.is_some() {
            self.loaded.track();
        }
        (self.render).run(request)
    }
}
pub fn plain_text_adapter() -> CodeHighlightAdapter {
    CodeHighlightAdapter::new(|_| None)
}
pub fn use_highlight() -> CodeHighlightAdapter {
    use_context().unwrap_or_else(plain_text_adapter)
}
pub fn use_load_language() -> Callback<String> {
    let adapter = use_highlight();
    Callback::new(move |s: String| adapter.load_language(&s))
}

#[component]
pub fn CodeHighlightAdapterProvider(
    adapter: CodeHighlightAdapter,
    children: Children,
) -> impl IntoView {
    view! {<Provider value=adapter>{children()}</Provider>}
}
pub fn strip_shiki_code_blocks(html: &str) -> String {
    let mut result = html.to_string();
    for tag in ["pre", "code"] {
        if let Some(start) = result.find(&format!("<{tag}"))
            && let Some(end) = result[start..].find('>')
        {
            result.replace_range(start..=start + end, "");
            result = result.replacen(&format!("</{tag}>"), "", 1);
        }
    }
    result
}

fn invoke(receiver: &JsValue, key: &str, first: &JsValue, second: &JsValue) -> Option<JsValue> {
    Reflect::get(receiver, &key.into())
        .ok()?
        .dyn_into::<Function>()
        .ok()?
        .call2(receiver, first, second)
        .ok()
}

// Only text and syntax spans cross the adapter boundary. Never render code as raw HTML.
fn tokens_from_markup(html: &str) -> Option<Vec<CodeToken>> {
    fn collect(parent: &web_sys::Node, classes: &str, style: &str, output: &mut Vec<CodeToken>) {
        let nodes = parent.child_nodes();
        for i in 0..nodes.length() {
            let Some(n) = nodes.item(i) else {
                continue;
            };
            if n.node_type() == web_sys::Node::TEXT_NODE {
                output.push(CodeToken {
                    text: n.node_value().unwrap_or_default(),
                    class: classes.into(),
                    style: style.into(),
                });
            } else if let Some(span) = n.dyn_ref::<web_sys::Element>()
                && span.tag_name() == "SPAN"
            {
                let cls = crate::theme::join(&[classes, &span.class_name()]);
                let mut next = style.to_owned();
                if let Some(s) = span.get_attribute("style") {
                    for value in s.split(';') {
                        if let Some((name, content)) = value.split_once(':')
                            && matches!(
                                name.trim(),
                                "color"
                                    | "background-color"
                                    | "font-style"
                                    | "font-weight"
                                    | "text-decoration"
                            )
                            && !content.contains(['(', ')'])
                        {
                            next.push_str(value);
                            next.push(';');
                        }
                    }
                }
                collect(&n, &cls, &next, output);
            }
        }
    }
    let template = document()
        .create_element("template")
        .ok()?
        .dyn_into::<web_sys::HtmlTemplateElement>()
        .ok()?;
    template.set_inner_html(html);
    let mut tokens = Vec::new();
    collect(&template.content(), "", "", &mut tokens);
    Some(tokens)
}
pub fn create_highlight_js_adapter(highlighter: JsValue) -> CodeHighlightAdapter {
    let context = StoredValue::new_local(highlighter);
    CodeHighlightAdapter::new(move |r| {
        context.with_value(|h| {
            let lang = if invoke(
                h,
                "getLanguage",
                &r.language.clone().into(),
                &JsValue::UNDEFINED,
            )?
            .is_truthy()
            {
                r.language
            } else {
                "plaintext".into()
            };
            let opts = Object::new();
            Reflect::set(&opts, &"language".into(), &lang.clone().into()).ok()?;
            let value = invoke(h, "highlight", &r.code.into(), &opts)?;
            let html = Reflect::get(&value, &"value".into()).ok()?.as_string()?;
            Some(HighlightedCode {
                class: format!("hljs {lang}"),
                tokens: tokens_from_markup(&html)?,
                ..Default::default()
            })
        })
    })
}
pub fn create_shiki_adapter(
    highlighter: JsValue,
    light_theme: impl Into<String>,
    dark_theme: impl Into<String>,
) -> CodeHighlightAdapter {
    let context = StoredValue::new_local(highlighter);
    let (light, dark) = (light_theme.into(), dark_theme.into());
    CodeHighlightAdapter::new(move |r| {
        context.with_value(|h| {
            let opts = Object::new();
            let theme = if r.color_scheme == ColorScheme::Dark {
                &dark
            } else {
                &light
            };
            Reflect::set(&opts, &"lang".into(), &r.language.into()).ok()?;
            Reflect::set(&opts, &"theme".into(), &theme.as_str().into()).ok()?;
            let html = invoke(h, "codeToHtml", &r.code.into(), &opts)?.as_string()?;
            Some(HighlightedCode {
                tokens: tokens_from_markup(&strip_shiki_code_blocks(&html))?,
                ..Default::default()
            })
        })
    })
}

#[cfg(feature = "syntect")]
pub fn create_syntect_adapter() -> CodeHighlightAdapter {
    use std::sync::LazyLock;
    use syntect::{
        easy::HighlightLines,
        highlighting::{FontStyle, ThemeSet},
        parsing::SyntaxSet,
        util::LinesWithEndings,
    };
    static SYNTAX: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
    static THEMES: LazyLock<ThemeSet> = LazyLock::new(ThemeSet::load_defaults);
    CodeHighlightAdapter::new(|r| {
        let syntax = SYNTAX.find_syntax_by_token(&r.language)?;
        let key = if r.color_scheme == ColorScheme::Dark {
            "base16-ocean.dark"
        } else {
            "InspiredGitHub"
        };
        let mut renderer = HighlightLines::new(syntax, THEMES.themes.get(key)?);
        let mut tokens = Vec::new();
        for line in LinesWithEndings::from(r.code.as_str()) {
            for (s, t) in renderer.highlight_line(line, &SYNTAX).ok()? {
                let c = s.foreground;
                let mut style = format!("color:#{:02x}{:02x}{:02x};", c.r, c.g, c.b);
                if s.font_style.contains(FontStyle::BOLD) {
                    style.push_str("font-weight:bold;");
                }
                if s.font_style.contains(FontStyle::ITALIC) {
                    style.push_str("font-style:italic;");
                }
                if s.font_style.contains(FontStyle::UNDERLINE) {
                    style.push_str("text-decoration:underline;");
                }
                tokens.push(CodeToken {
                    text: t.to_owned(),
                    style,
                    ..Default::default()
                });
            }
        }
        Some(HighlightedCode {
            tokens,
            ..Default::default()
        })
    })
}

pub(super) fn highlighted(
    code: Signal<String>,
    language: Signal<String>,
    scheme: Option<ColorScheme>,
) -> Memo<Option<HighlightedCode>> {
    let adapter = use_highlight();
    let computed = use_computed_color_scheme();
    Effect::new(move |_| adapter.load_language(&language.get()));
    Memo::new(move |_| {
        adapter.highlight(HighlightRequest {
            code: code.get(),
            language: language.get(),
            color_scheme: scheme
                .filter(|s| *s != ColorScheme::Auto)
                .unwrap_or_else(|| computed.get()),
        })
    })
}
