mod adapters;
mod diff;
mod json_viewer;
pub use adapters::*;
pub use diff::*;
pub use json_viewer::*;

use crate::{
    ActionIcon, ScrollArea,
    classes::{code_highlight as css, unstyled_button},
    files::clipboard_handler,
    floating::{FLOAT_CSS, Floating},
    theme::*,
};
use leptos::{context::Provider, prelude::*};

pub fn normalize_code(code: &str, with_first_line_indentation: bool) -> &str {
    if !with_first_line_indentation {
        return code.trim();
    }
    let mut code = code.trim_end();
    while let Some((line, tail)) = code.split_once('\n') {
        if !line.trim().is_empty() {
            break;
        }
        code = tail;
    }
    code
}

#[derive(Clone, Copy)]
pub struct CodeHighlightContext {
    styles: StoredValue<Styles>,
    selector: &'static str,
    pub color_scheme: Option<ColorScheme>,
}
pub fn use_code_highlight_context() -> CodeHighlightContext {
    expect_context()
}
impl CodeHighlightContext {
    fn new(styles: Styles, selector: &'static str, color_scheme: Option<ColorScheme>) -> Self {
        Self {
            styles: StoredValue::new(styles.resolve(selector)),
            selector,
            color_scheme,
        }
    }
    pub fn class(self, name: &str, base: &str) -> String {
        self.styles.with_value(|s| {
            s.classes(
                name,
                &base.replace(
                    "mantine-CodeHighlight-",
                    &format!("mantine-{}-", self.selector),
                ),
            )
        })
    }
    pub fn css(self, name: &str, base: &str) -> String {
        self.styles.with_value(|s| s.css(name, base))
    }
    fn attrs(self) -> Option<&'static str> {
        match self.color_scheme {
            Some(ColorScheme::Light) => Some("light"),
            Some(ColorScheme::Dark) => Some("dark"),
            _ => None,
        }
    }
    fn offset(self) -> Option<&'static str> {
        flag(self.selector == "CodeHighlightTabs")
    }
}

fn code_vars(background: &str, radius_value: &str, max_height: &str) -> String {
    let mut vars = String::new();
    set(&mut vars, "--ch-max-height", &length(max_height));
    if !background.is_empty() {
        set(&mut vars, "--ch-background", &color(background));
    }
    set(&mut vars, "--ch-radius", &radius(radius_value));
    vars
}
fn code_element(
    ctx: CodeHighlightContext,
    code: Signal<String>,
    language: Signal<String>,
    inline: bool,
    border: bool,
    vars: String,
) -> AnyView {
    let result = adapters::highlighted(code, language, ctx.color_scheme);
    let (class, style) = if inline {
        (
            ctx.class(
                "inlineCodeHighlight",
                &join(&[css::INLINE_CODE_HIGHLIGHT, css::CODE_HIGHLIGHT]),
            ),
            ctx.css("inlineCodeHighlight", &vars),
        )
    } else {
        (ctx.class("code", css::CODE), ctx.css("code", ""))
    };
    view!{<code data-with-border=flag(inline&&border)
        class=move||result.with(|r|r.as_ref().map_or_else(||class.clone(),|r|join(&[&class,&r.class])))
        style=move||result.with(|r|r.as_ref().map_or_else(||style.clone(),|r|format!("{style};{}",r.style)))>
        {move||if let Some(r)=result.get(){
            r.tokens.into_iter().map(|t|if t.class.is_empty()&&t.style.is_empty(){t.text.into_any()}else{
                view!{<span class=opt(t.class) style=opt(t.style)>{t.text}</span>}.into_any()
            }).collect_view().into_any()
        }else{code.get().into_any()}}
    </code>}.into_any()
}

#[component]
pub fn InlineCodeHighlight(
    #[prop(into)] code: Signal<String>,
    #[prop(optional, into)] language: Signal<String>,
    #[prop(optional, into)] background: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] code_color_scheme: Option<ColorScheme>,
    #[prop(optional)] with_border: bool,
    #[prop(optional)] with_first_line_indentation: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let ctx = CodeHighlightContext::new(styles, "InlineCodeHighlight", code_color_scheme);
    let display = Signal::derive(move || {
        code.with(|c| normalize_code(c, with_first_line_indentation).to_owned())
    });
    code_element(
        ctx,
        display,
        language,
        true,
        with_border,
        code_vars(&background, &radius, ""),
    )
}

#[component]
pub fn CodeHighlightControl(
    #[prop(optional, into)] tooltip_label: Signal<String>,
    #[prop(optional, into)] aria_label: Option<Signal<String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] on_click: Option<Callback<web_sys::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let ctx = use_code_highlight_context();
    let label = aria_label.unwrap_or(tooltip_label);
    let anchor = id("code-control");
    let panel = id("code-tooltip");
    let node = NodeRef::new();
    let shown = RwSignal::new(false);
    let mut config = Floating::at(anchor.clone(), "bottom");
    config.width = String::new();
    config.return_focus = false;
    config.attach(node, shown.into(), Callback::new(move |_| shown.set(false)));
    let show = move || {
        if !tooltip_label.with_untracked(String::is_empty) {
            shown.set(true);
        }
    };
    let styles = Styles::default()
        .class("root", ctx.class("control", css::CONTROL))
        .style("root", ctx.css("control", ""));
    let tooltip = ctx.class(
        "controlTooltip",
        &join(&[crate::classes::tooltip::TOOLTIP, css::CONTROL_TOOLTIP]),
    );
    let panel_id = panel.clone();
    view! {
        <ActionIcon variant="none" styles disabled attr:id=anchor attr:aria-label=move||opt(label.get())
            attr:aria-describedby=move||shown.get().then(||panel_id.clone()) attr:data-code-color-scheme=ctx.attrs()
            on:pointerenter=move|_|show() on:pointerleave=move|_|shown.set(false)
            on:focus=move|_|show() on:blur=move|_|shown.set(false) on:click=move|e|if let Some(f)=on_click{f.run(e);}>
            {children()}
        </ActionIcon>
        {move||shown.get().then(||view!{<div role="tooltip" popover="manual" node_ref=node id=panel.clone()
            class=tooltip.clone() style=ctx.css("controlTooltip",&format!("{FLOAT_CSS};font-size:var(--mantine-font-size-sm)"))
            data-code-color-scheme=ctx.attrs()>{move||tooltip_label.get()}</div>})}
    }
}

const ICON_BOX: &str = "M0 0h24v24H0z";
fn copy_icon(copied: RwSignal<bool>, size: Option<u32>) -> impl IntoView {
    view! {<svg viewBox="0 0 24 24" stroke-width="2" stroke="currentColor" fill="none" stroke-linecap="round" stroke-linejoin="round" width=size height=size aria-hidden="true">
        <path stroke="none" d=ICON_BOX fill="none"/>
        <path d=move||if copied.get(){"M5 12l5 5l10 -10"}else{"M8 8m0 2a2 2 0 0 1 2 -2h8a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2z"}/>
        {move||(!copied.get()).then(||view!{<path d="M16 8v-2a2 2 0 0 0 -2 -2h-8a2 2 0 0 0 -2 2v8a2 2 0 0 0 2 2h2"/>})}
    </svg>}
}
fn expand_icon(expanded: RwSignal<bool>) -> impl IntoView {
    view! {<svg viewBox="0 0 24 24" stroke-width="2" stroke="currentColor" fill="none" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path stroke="none" d=ICON_BOX fill="none"/>
        <path d=move||if expanded.get(){"M12 13v-8l-3 3m6 0l-3 -3"}else{"M12 11v8l3 -3m-6 0l3 3"}/>
        {[9,14,19,4].map(|x|view!{<path d=move||format!("M{x} {}l1 0",if expanded.get(){17}else{7})/>})}
    </svg>}
}

#[derive(Clone)]
pub struct CodeFile {
    pub file_name: String,
    pub code: String,
    pub language: String,
    pub icon: Option<ViewFn>,
}
impl CodeFile {
    pub fn new(
        file_name: impl Into<String>,
        language: impl Into<String>,
        code: impl Into<String>,
    ) -> Self {
        Self {
            file_name: file_name.into(),
            language: language.into(),
            code: code.into(),
            icon: None,
        }
    }
}
struct Block {
    ctx: CodeHighlightContext,
    code: Signal<String>,
    language: Signal<String>,
    expanded: RwSignal<bool>,
    on_expanded_change: Option<Callback<bool>>,
    with_border: bool,
    with_line_numbers: bool,
    with_copy_button: bool,
    with_expand_button: bool,
    expand_code_label: String,
    collapse_code_label: String,
    copy_label: String,
    copied_label: String,
    controls: Option<ViewFnOnce>,
    vars: String,
}
impl Block {
    fn render(self) -> AnyView {
        let Self {
            ctx,
            code,
            language,
            expanded,
            on_expanded_change,
            with_border,
            with_line_numbers,
            with_copy_button,
            with_expand_button,
            expand_code_label,
            collapse_code_label,
            copy_label,
            copied_label,
            controls,
            vars,
        } = self;
        let change = move |new| {
            expanded.set(new);
            if let Some(f) = on_expanded_change {
                f.run(new);
            }
        };
        let copy=with_copy_button.then(||{
            let copied=RwSignal::new(false);
            let click=clipboard_handler(code,2000,copied,None);
            let tooltip=Signal::derive(move||if copied.get(){copied_label.clone()}else{copy_label.clone()});
            let label=Signal::derive(move||if copied.get(){tooltip.get()}else{format!("{} code",tooltip.get())});
            view!{<CodeHighlightControl tooltip_label=tooltip aria_label=label on_click=click>{copy_icon(copied,None)}</CodeHighlightControl>}
        });
        let expand=with_expand_button.then(||{
            let label=expand_code_label.clone();
            let tooltip=Signal::derive(move||if expanded.get(){collapse_code_label.clone()}else{label.clone()});
            view!{<CodeHighlightControl tooltip_label=tooltip on_click=Callback::new(move|_|change(!expanded.get_untracked()))>{expand_icon(expanded)}</CodeHighlightControl>}
        });
        let scroll = Styles::default()
            .class("root", ctx.class("scrollarea", css::SCROLLAREA))
            .style("root", ctx.css("scrollarea", ""))
            .style("viewport", "overscroll-behavior-inline:none");
        let count = Memo::new(move |_| code.with(|s| s.split('\n').count()));
        view!{<div class=ctx.class("codeHighlight",css::CODE_HIGHLIGHT) style=ctx.css("codeHighlight",&vars) dir="ltr"
            data-code-color-scheme=ctx.attrs() data-with-border=flag(with_border)>
            {(controls.is_some()||with_copy_button||with_expand_button).then(||view!{
                <div class=ctx.class("controls",css::CONTROLS) style=ctx.css("controls","") data-with-offset=ctx.offset()>
                    {controls.map(ViewFnOnce::run)}{expand}{copy}
                </div>
            })}
            <ScrollArea scrollbar_size="4" styles=scroll attr:dir="ltr" attr:data-collapsed=move||flag(!expanded.get())>
                <div class=ctx.class("codeWrapper",css::CODE_WRAPPER) style=ctx.css("codeWrapper","")>
                    {with_line_numbers.then(||view!{<div class=ctx.class("lineNumbers",css::LINE_NUMBERS) data-with-offset=ctx.offset() style=ctx.css("lineNumbers","")>
                        {move||(1..=count.get()).map(|n|view!{<div>{n}</div>}).collect_view()}
                    </div>})}
                    <pre class=ctx.class("pre",css::PRE) style=ctx.css("pre","") data-with-offset=ctx.offset()>{code_element(ctx,code,language,false,false,String::new())}</pre>
                </div>
            </ScrollArea>
            <button type="button" class=ctx.class("showCodeButton",&join(&["mantine-focus-auto",css::SHOW_CODE_BUTTON,unstyled_button::ROOT]))
                style=ctx.css("showCodeButton","") data-hidden=move||flag(expanded.get()) on:click=move|_|change(true)
                data-code-color-scheme=ctx.attrs()>{expand_code_label}</button>
        </div>}.into_any()
    }
}

macro_rules! code_component{
    ($name:ident,$code:ty,$selector:literal, $($args:tt)*)=>{
        #[component]
        pub fn $name(
            #[prop(into)] code:$code,
            $($args)*
            #[prop(optional)]expanded:Option<RwSignal<bool>>,
            #[prop(default=true)]default_expanded:bool,
            #[prop(optional)]on_expanded_change:Option<Callback<bool>>,
            #[prop(optional,into)]max_collapsed_height:String,
            #[prop(default=true)]with_copy_button:bool,
            #[prop(optional)]with_expand_button:bool,
            #[prop(optional)]with_border:bool,
            #[prop(optional)]with_line_numbers:bool,
            #[prop(optional)]with_first_line_indentation:bool,
            #[prop(default="Expand code".into(),into)]expand_code_label:String,
            #[prop(default="Collapse code".into(),into)]collapse_code_label:String,
            #[prop(default="Copy".into(),into)]copy_label:String,
            #[prop(default="Copied".into(),into)]copied_label:String,
            #[prop(optional,into)]background:String,
            #[prop(optional,into)]radius:String,
            #[prop(optional,into)]controls:Option<ViewFnOnce>,
            #[prop(optional)]code_color_scheme:Option<ColorScheme>,
            #[prop(optional)]styles:Styles,
        )->impl IntoView{
            let ctx=CodeHighlightContext::new(styles,$selector,code_color_scheme);
            let expanded=expanded.unwrap_or_else(||RwSignal::new(default_expanded));
            let make=move|source:Signal<String>,language:Signal<String>|{
                let code=Signal::derive(move||source.with(|s|normalize_code(s,with_first_line_indentation).to_owned()));
                let vars=code_vars(&background,&radius,&max_collapsed_height);
                Block{ctx,code,language,expanded,on_expanded_change,with_border,with_line_numbers,
                    with_copy_button,with_expand_button,expand_code_label,collapse_code_label,copy_label,copied_label,controls,vars}
            };
            view!{<Provider value=ctx>{code_component!(@render $name,code,ctx,make,$($args)*)}</Provider>}
        }
    };
    (@render CodeHighlight,$code:ident,$ctx:ident,$make:ident,#[prop($($opt:tt)*)]$lang:ident:$ty:ty,)=>{$make($code,$lang).render()};
    (@render CodeHighlightTabs,$code:ident,$ctx:ident,$make:ident,
        #[prop($($o1:tt)*)]$active:ident:$t1:ty,
        #[prop($($o2:tt)*)]$default:ident:$t2:ty,
        #[prop($($o3:tt)*)]$change:ident:$t3:ty,
        #[prop($($o4:tt)*)]$icon:ident:$t4:ty,)=>{
        files($ctx,$code,$active.unwrap_or_else(||RwSignal::new($default)),$change,$icon,$make)
    };
}
code_component!(CodeHighlight,Signal<String>,"CodeHighlight",#[prop(optional,into)]language:Signal<String>,);
code_component!(CodeHighlightTabs,Signal<Vec<CodeFile>>,"CodeHighlightTabs",
    #[prop(optional)]active_tab:Option<RwSignal<usize>>,
    #[prop(optional)]default_active_tab:usize,
    #[prop(optional)]on_tab_change:Option<Callback<usize>>,
    #[prop(optional)]get_file_icon:Option<Callback<String,AnyView>>,);

fn files(
    ctx: CodeHighlightContext,
    files: Signal<Vec<CodeFile>>,
    active: RwSignal<usize>,
    on_change: Option<Callback<usize>>,
    get_icon: Option<Callback<String, AnyView>>,
    make: impl FnOnce(Signal<String>, Signal<String>) -> Block,
) -> AnyView {
    let select = move |index| {
        if active.get_untracked() != index {
            active.set(index);
            if let Some(f) = on_change {
                f.run(index);
            }
        }
    };
    Effect::new(move |_| {
        let n = files.with(Vec::len);
        if active.get() >= n {
            select(n.saturating_sub(1));
        }
    });
    let buttons = move || {
        files.get().into_iter().enumerate().map(|(i,item)|{
        let icon=item.icon.map(|f|f.run()).or_else(||get_icon.map(|f|f.run(item.file_name.clone())));
        view!{<button type="button" class=ctx.class("file",&join(&["mantine-focus-auto",css::FILE,unstyled_button::ROOT]))
            style=ctx.css("file","") data-active=move||flag(active.get()==i) aria-pressed=move||(active.get()==i).to_string()
            data-color-scheme=ctx.attrs() on:click=move|_|select(i)>
            {icon.map(|v|view!{<span class=ctx.class("fileIcon",css::FILE_ICON)>{v}</span>})}<span>{item.file_name}</span>
        </button>}
    }).collect_view()
    };
    let scroll =
        Styles::default().class("root", ctx.class("filesScrollarea", css::FILES_SCROLLAREA));
    let code = Signal::derive(move || {
        files.with(|v| {
            v.get(active.get())
                .map(|f| f.code.clone())
                .unwrap_or_default()
        })
    });
    let language = Signal::derive(move || {
        files.with(|v| {
            v.get(active.get())
                .map(|f| f.language.clone())
                .unwrap_or_default()
        })
    });
    let block = make(code, language);
    view!{<div class=ctx.class("root",css::ROOT) style=ctx.css("root","") hidden=move||files.with(Vec::is_empty)>
        <ScrollArea kind="never" styles=scroll attr:dir="ltr"><div class=ctx.class("files",css::FILES)>{buttons}</div></ScrollArea>
        {block.render()}
    </div>}.into_any()
}
