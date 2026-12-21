use crate::{
    CloseButton, Loader,
    classes::{self, drawer, modal, modal_base as base},
    theme::*,
};
use leptos::prelude::*;
use std::time::Duration;
use web_sys::HtmlDialogElement;

#[component]
pub fn Paper(
    #[prop(optional)] node_ref: Option<NodeRef<leptos::html::Div>>,
    #[prop(optional, into)] padding: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] shadow: String,
    #[prop(optional)] with_border: bool,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Paper");
    let mut css = String::new();
    set(&mut css, "--paper-radius", &crate::radius(&radius));
    set(
        &mut css,
        "--paper-shadow",
        &size_var("mantine-shadow", &shadow),
    );
    set(&mut css, "padding", &spacing(&padding));
    view! {<div node_ref=node_ref.unwrap_or_default() class=styles.classes("root",classes::paper::ROOT) style=styles.css("root",&css) data-with-border=flag(with_border)>{children()}</div>}
}

#[component]
pub fn Overlay(
    #[prop(optional, into)] color: String,
    #[prop(optional)] opacity: Option<f32>,
    #[prop(default = 0.6)] background_opacity: f32,
    #[prop(optional, into)] gradient: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] blur: String,
    #[prop(default = 200)] z_index: i32,
    #[prop(optional)] fixed: bool,
    #[prop(optional)] center: bool,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let styles = styles.resolve("Overlay");
    let bg = if gradient.is_empty() {
        alpha(
            if color.is_empty() { "#000" } else { &color },
            background_opacity,
        )
    } else {
        gradient
    };
    let mut css = format!("--overlay-bg:{bg};--overlay-z-index:{z_index};");
    if let Some(opacity) = opacity {
        set(&mut css, "opacity", &opacity.to_string());
    }
    if !blur.is_empty() {
        set(
            &mut css,
            "--overlay-filter",
            &format!("blur({})", length(&blur)),
        );
    }
    set(&mut css, "--overlay-radius", &crate::radius(&radius));
    view! {<div class=styles.classes("root",classes::overlay::ROOT) style=styles.css("root",&css)
    data-fixed=flag(fixed) data-center=flag(center)>{children.map(|v|v())}</div>}
}

#[component]
pub fn LoadingOverlay(
    #[prop(into)] visible: Signal<bool>,
    #[prop(default = 400)] z_index: i32,
    #[prop(optional, into)] blur: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional, into)] color: String,
    #[prop(optional, into)] loader: Option<ViewFn>,
) -> impl IntoView {
    use classes::loading_overlay as css;
    move || {
        visible.get().then(||{
        let spinner=loader.as_ref().map(ViewFn::run).unwrap_or_else(||view!{<Loader color=color.clone()/>}.into_any());
        view!{
            <div class=css::ROOT style=format!("--lo-z-index:{z_index}")>
                <div class=css::LOADER>{spinner}</div>
                <Overlay color="#fff" blur=blur.clone() radius=radius.clone() z_index=z_index styles=Styles::default().class("root",format!("{} mantine-dark-hidden",css::OVERLAY))/>
                <Overlay color="#000" blur=blur.clone() radius=radius.clone() z_index=z_index styles=Styles::default().class("root",format!("{} mantine-light-hidden",css::OVERLAY))/>
            </div>
        }
    })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    fn transform(self) -> &'static str {
        match self {
            Self::Left => "translateX(-100%)",
            Self::Right => "translateX(100%)",
            Self::Top => "translateY(-100%)",
            Self::Bottom => "translateY(100%)",
        }
    }
}

fn reduced_motion() -> bool {
    window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|v| v.matches())
}

#[derive(Clone, Copy, Debug)]
pub struct SurfaceStack {
    pub stack: RwSignal<Vec<String>>,
}
impl Default for SurfaceStack {
    fn default() -> Self {
        Self {
            stack: RwSignal::new(Vec::new()),
        }
    }
}
impl SurfaceStack {
    pub fn open(self, key: impl Into<String>) {
        let key = key.into();
        self.stack.update(|stack| {
            stack.retain(|s| s != &key);
            stack.push(key);
        });
    }
    pub fn close(self, key: &str) {
        self.stack.try_update(|items| items.retain(|s| s != key));
    }
    pub fn toggle(self, key: impl Into<String>) {
        let key = key.into();
        if self.stack.with_untracked(|v| v.contains(&key)) {
            self.close(&key);
        } else {
            self.open(key);
        }
    }
    pub fn close_all(self) {
        self.stack.set(Vec::new());
    }
    pub fn opened(self, key: impl Into<String>) -> Signal<bool> {
        let key = key.into();
        Signal::derive(move || self.stack.with(|s| s.contains(&key)))
    }
    pub fn on_close(self, key: impl Into<String>) -> Callback<()> {
        let key = key.into();
        Callback::new(move |_| self.close(&key))
    }
    pub fn current(self) -> Option<String> {
        self.stack.with(|s| s.last().cloned())
    }
}
pub fn use_modals_stack() -> SurfaceStack {
    SurfaceStack::default()
}
pub use use_modals_stack as use_drawers_stack;

#[derive(Clone, Copy)]
struct MountedStack(SurfaceStack);
#[component]
pub fn ModalStack(children: Children) -> impl IntoView {
    view! {<leptos::context::Provider value=MountedStack(SurfaceStack::default())>{children()}</leptos::context::Provider>}
}
pub use ModalStack as DrawerStack;
pub use ModalStackProps as DrawerStackProps;

#[derive(Clone)]
struct SurfaceParts {
    name: &'static str,
    inner: &'static str,
    content: &'static str,
    header: &'static str,
    styles: Styles,
    active: RwSignal<bool>,
    top: Signal<bool>,
    title_id: String,
    body_id: String,
    title: RwSignal<bool>,
    body: RwSignal<bool>,
    close: Callback<()>,
    outside: bool,
    full_screen: bool,
    z_index: i32,
    transform: &'static str,
    sheet: String,
    transition: String,
}
impl SurfaceParts {
    fn class(&self, part: &str, base: &str, extra: &str) -> String {
        self.styles.classes(
            part,
            &join(&[
                base.split_whitespace().next().unwrap_or_default(),
                extra,
                &format!("mantine-{}-{part}", self.name),
            ]),
        )
    }
}

#[component]
pub fn ModalBaseHeader(children: Children) -> impl IntoView {
    let ctx = expect_context::<SurfaceParts>();
    view! {<header class=ctx.class("header",base::HEADER,ctx.header) style=ctx.styles.css("header","")>{children()}</header>}
}
#[component]
pub fn ModalBaseBody(children: Children) -> impl IntoView {
    let ctx = expect_context::<SurfaceParts>();
    let present = ctx.body;
    present.set(true);
    on_cleanup(move || {
        present.try_set(false);
    });
    view! {<div class=ctx.class("body",base::BODY,"") id=ctx.body_id style=ctx.styles.css("body","")>{children()}</div>}
}
#[component]
pub fn ModalBaseTitle(children: Children) -> impl IntoView {
    let ctx = expect_context::<SurfaceParts>();
    let present = ctx.title;
    present.set(true);
    on_cleanup(move || {
        present.try_set(false);
    });
    view! {<h2 class=ctx.class("title",base::TITLE,"") id=ctx.title_id style=ctx.styles.css("title","")>{children()}</h2>}
}
#[component]
pub fn ModalBaseCloseButton(
    #[prop(default="Close".into(),into)] aria_label: String,
    #[prop(optional, into)] size: String,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    let ctx = expect_context::<SurfaceParts>();
    let close = ctx.close;
    let styles = Styles::default()
        .class("root", ctx.class("close", base::CLOSE, ""))
        .style("root", ctx.styles.css("close", ""));
    view! {<CloseButton size styles attr:aria-label=aria_label on:click=move|_|{
        if let Some(f)=on_click{f.run(());}close.run(());
    }/>}
}
#[component]
pub fn ModalBaseOverlay(
    #[prop(optional, into)] color: String,
    #[prop(default = 0.6)] opacity: f32,
    #[prop(optional, into)] blur: String,
) -> impl IntoView {
    let ctx = expect_context::<SurfaceParts>();
    let mut vars = format!("--overlay-z-index:{};{}", ctx.z_index, ctx.transition);
    if !color.is_empty() || opacity != 0.6 {
        set(
            &mut vars,
            "--overlay-bg",
            &alpha(if color.is_empty() { "#000" } else { &color }, opacity),
        );
    }
    if !blur.is_empty() {
        set(
            &mut vars,
            "--overlay-filter",
            &format!("blur({})", length(&blur)),
        );
    }
    view! {<div class=ctx.class("overlay","",classes::overlay::ROOT) data-fixed="true" style=ctx.styles.css("overlay",&vars)
    style:opacity=move||if ctx.top.get()&&ctx.active.get(){"1"}else{"0"}
    on:click=move|_|if ctx.outside&&ctx.top.get_untracked(){ctx.close.run(());}></div>}
}
#[component]
pub fn ModalBaseContent(children: Children) -> impl IntoView {
    let ctx = expect_context::<SurfaceParts>();
    let drawer = ctx.name == "Drawer";
    view! {<div class=ctx.class("inner",base::INNER,ctx.inner) style=ctx.styles.css("inner","")>
        <section class=ctx.class("content",base::CONTENT,&join(&[ctx.content,classes::paper::ROOT]))
            style=ctx.styles.css("content",&ctx.sheet) data-modal-content=flag(!drawer)
            style:transform=move||if ctx.active.get(){"none"}else{ctx.transform}
            style:opacity=move||if ctx.top.get()&&(drawer||ctx.active.get()){"1"}else{"0"}
            inert=move||!ctx.top.get() data-reduce-motion="true" data-full-screen=flag(ctx.full_screen)>
            {children()}
        </section>
    </div>}
}

pub use ModalBaseBody as ModalBody;
pub use ModalBaseBody as DrawerBody;
pub use ModalBaseBodyProps as ModalBodyProps;
pub use ModalBaseBodyProps as DrawerBodyProps;
pub use ModalBaseCloseButton as ModalCloseButton;
pub use ModalBaseCloseButton as DrawerCloseButton;
pub use ModalBaseCloseButtonProps as ModalCloseButtonProps;
pub use ModalBaseCloseButtonProps as DrawerCloseButtonProps;
pub use ModalBaseContent as ModalContent;
pub use ModalBaseContent as DrawerContent;
pub use ModalBaseContentProps as ModalContentProps;
pub use ModalBaseContentProps as DrawerContentProps;
pub use ModalBaseHeader as ModalHeader;
pub use ModalBaseHeader as DrawerHeader;
pub use ModalBaseHeaderProps as ModalHeaderProps;
pub use ModalBaseHeaderProps as DrawerHeaderProps;
pub use ModalBaseOverlay as ModalOverlay;
pub use ModalBaseOverlay as DrawerOverlay;
pub use ModalBaseOverlayProps as ModalOverlayProps;
pub use ModalBaseOverlayProps as DrawerOverlayProps;
pub use ModalBaseTitle as ModalTitle;
pub use ModalBaseTitle as DrawerTitle;
pub use ModalBaseTitleProps as ModalTitleProps;
pub use ModalBaseTitleProps as DrawerTitleProps;

struct Surface {
    stack_id: String,
    opened: Signal<bool>,
    on_close: Callback<()>,
    on_open: Option<Callback<HtmlDialogElement>>,
    title: String,
    aria_label: Signal<String>,
    position: Option<Side>,
    size: String,
    padding: String,
    offset: String,
    radius: String,
    shadow: String,
    z_index: i32,
    duration: u64,
    with_close_button: bool,
    with_overlay: bool,
    close_on_escape: bool,
    close_on_click_outside: bool,
    lock_scroll: bool,
    centered: bool,
    full_screen: bool,
    styles: Styles,
}

impl Surface {
    fn draw(self, children: Children, compound: bool) -> impl IntoView {
        let Self {
            stack_id,
            opened,
            on_close,
            on_open,
            title,
            aria_label,
            position,
            size,
            padding,
            offset,
            radius,
            shadow,
            z_index,
            duration,
            with_close_button,
            with_overlay,
            close_on_escape,
            close_on_click_outside,
            lock_scroll,
            centered,
            full_screen,
            styles,
        } = self;
        let is_drawer = position.is_some();
        let (name, root, inner, content, header) = if is_drawer {
            (
                "Drawer",
                drawer::ROOT,
                drawer::INNER,
                drawer::CONTENT,
                drawer::HEADER,
            )
        } else {
            (
                "Modal",
                modal::ROOT,
                modal::INNER,
                modal::CONTENT,
                modal::HEADER,
            )
        };
        let styles = styles.resolve(name);
        let key = id("dialog");
        let title_id = format!("{key}-title");
        let has_title = RwSignal::new(false);
        let has_body = RwSignal::new(false);
        let stack = use_context::<MountedStack>().map(|s| s.0);
        let stack_id = StoredValue::new(opt(stack_id).unwrap_or_else(|| key.clone()));
        if let Some(stack) = stack {
            Effect::new(move |_| {
                if opened.get() {
                    let id = stack_id.get_value();
                    stack.open(id.clone());
                    on_cleanup(move || stack.close(&id));
                }
            });
        }
        let top = Signal::derive(move || {
            stack
                .and_then(SurfaceStack::current)
                .is_none_or(|s| s == stack_id.get_value())
        });
        let body_id = format!("{key}-body");
        let mut vars = format!(
            "--mb-z-index:{z_index};inset:0;margin:0;padding:0;width:100%;height:100dvh;max-width:none;max-height:none;overflow:clip;border:0;background:transparent;color:inherit;"
        );
        if lock_scroll {
            set(&mut vars, "overscroll-behavior", "contain");
        }
        set(&mut vars, "--mb-padding", &spacing(&padding));
        set(
            &mut vars,
            "--mb-shadow",
            &size_var("mantine-shadow", &shadow),
        );
        let mut sheet = String::new();
        if let Some(side) = position {
            set(&mut vars, "--drawer-size", &size_var("drawer-size", &size));
            set(&mut vars, "--drawer-offset", &length(&offset));
            if matches!(side, Side::Top | Side::Bottom) {
                set(
                    &mut vars,
                    "--drawer-flex",
                    "0 0 calc(100% - var(--drawer-offset) * 2)",
                );
                set(&mut vars, "--drawer-height", "var(--drawer-size)");
            }
            if side == Side::Right {
                set(&mut vars, "--drawer-justify", "flex-end");
            }
            if side == Side::Bottom {
                set(&mut vars, "--drawer-align", "flex-end");
            }
            if radius.is_empty() {
                set(&mut sheet, "--paper-radius", "0rem");
            }
        } else {
            set(&mut vars, "--modal-size", &size_var("modal-size", &size));
            set(&mut vars, "--modal-radius", &crate::radius(&radius));
            set(&mut vars, "--modal-y-offset", &length(&offset));
        }
        set(&mut sheet, "--paper-radius", &crate::radius(&radius));
        let reference = NodeRef::<leptos::html::Dialog>::new();
        let active = RwSignal::new(false);
        let transform = position.map_or("scale(0.97)", Side::transform);
        let show = move |dialog: HtmlDialogElement| {
            if !dialog.open() {
                let _ = dialog.show_modal();
                if let Some(f) = on_open {
                    f.run(dialog);
                }
            }
        };
        Effect::new(move |_| {
            let Some(element) = reference.get() else {
                return;
            };
            let dialog: HtmlDialogElement = element;
            let animate = duration != 0 && !reduced_motion();
            if opened.get() {
                show(dialog);
                if animate {
                    // Force an initial computed transform before starting the transition.
                    if let Some(el) = reference.get_untracked() {
                        let _ = el.client_width();
                    }
                }
                active.set(true);
            } else {
                active.set(false);
                if animate && dialog.open() {
                    set_timeout(
                        move || {
                            if opened.try_get_untracked() == Some(false) {
                                dialog.close();
                            }
                        },
                        Duration::from_millis(duration),
                    );
                } else {
                    dialog.close();
                }
            }
        });
        let transition = if duration > 0 {
            format!("transition:opacity {duration}ms ease,transform {duration}ms ease;")
        } else {
            String::new()
        };
        sheet.push_str(&transition);
        let ctx = SurfaceParts {
            name,
            inner,
            header,
            content,
            styles: styles.clone(),
            active,
            top,
            title_id: title_id.clone(),
            body_id: body_id.clone(),
            title: has_title,
            body: has_body,
            close: on_close,
            outside: close_on_click_outside,
            full_screen,
            z_index,
            transform: if duration > 0 { transform } else { "none" },
            sheet,
            transition,
        };
        view! {
            <dialog node_ref=reference class=styles.classes("root",root) id=key style=styles.css("root",&vars)
                data-full-screen=flag(full_screen) data-centered=flag(centered) data-lock-scroll=flag(lock_scroll)
                aria-modal="true" aria-label=move||opt(aria_label.get()) aria-labelledby=move||has_title.get().then(||title_id.clone()) aria-describedby=move||has_body.get().then(||body_id.clone())
                on:cancel=move|ev:web_sys::Event|{
                    ev.prevent_default();
                    if close_on_escape&&top.get_untracked(){on_close.run(());}
                }>
                <style>"dialog.mantine-Drawer-root::backdrop,dialog.mantine-Modal-root::backdrop{background:transparent}html:has(dialog[data-lock-scroll]:modal){overflow:hidden}@media(prefers-reduced-motion:reduce){dialog:modal [data-reduce-motion]{transition:none!important}}"</style>
                <leptos::context::Provider value=ctx>
                    {if compound{children()}else{
                        view!{
                            {with_overlay.then(||view!{<ModalBaseOverlay/>})}
                            <ModalBaseContent>
                                {(!title.is_empty()||with_close_button).then(||view!{
                                    <ModalBaseHeader>
                                        {opt(title).map(|text|view!{<ModalBaseTitle>{text}</ModalBaseTitle>})}
                                        {with_close_button.then(||view!{<ModalBaseCloseButton/>})}
                                    </ModalBaseHeader>
                                })}
                                <ModalBaseBody>{children()}</ModalBaseBody>
                            </ModalBaseContent>
                        }.into_any()
                    }}
                </leptos::context::Provider>
            </dialog>
        }
    }
}

macro_rules! surface {
    ($name:ident, $compound:literal,$position:expr $(,$side:ident)?)=>{
        #[component]
        pub fn $name(
            #[prop(into)] opened:Signal<bool>,
            #[prop(optional,into)] stack_id:String,
            on_close:Callback<()>,
            #[prop(optional)] on_open:Option<Callback<HtmlDialogElement>>,
            #[prop(optional,into)] title:String,
            #[prop(optional,into)] aria_label:Signal<String>,
            $(#[prop(default=Side::Left)] $side:Side,)?
            #[prop(optional,into)] size:String,
            #[prop(optional,into)] padding:String,
            #[prop(optional,into)] radius:String,
            #[prop(optional,into)] shadow:String,
            #[prop(optional,into)] offset:String,
            #[prop(default=200)] z_index:i32,
            #[prop(default=200)] duration:u64,
            #[prop(default=true)] with_close_button:bool,
            #[prop(default=true)] with_overlay:bool,
            #[prop(default=true)] close_on_escape:bool,
            #[prop(default=true)] close_on_click_outside:bool,
            #[prop(default=true)] lock_scroll:bool,
            #[prop(optional)] centered:bool,
            #[prop(optional)] full_screen:bool,
            #[prop(optional)] styles:Styles,
            children:Children
        )->impl IntoView{
            Surface{stack_id,opened,on_close,on_open,title,aria_label,position:$position,size,padding,radius,shadow,offset,z_index,duration,
                with_close_button,with_overlay,close_on_escape,close_on_click_outside,lock_scroll,centered,full_screen,styles}.draw(children,$compound)
        }
    };
}

surface!(Drawer, false, Some(position), position);
surface!(Modal, false, None);
surface!(ModalRoot, true, None);
surface!(DrawerRoot, true, Some(position), position);
pub use ModalRoot as ModalBase;
pub use ModalRootProps as ModalBaseProps;

#[component]
pub fn Dialog(
    #[prop(into)] opened: Signal<bool>,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional, into)] size: String,
    #[prop(default="bottom:20px;right:20px;".into(),into)] position: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let mut css = format!("position:fixed;{position}z-index:200;");
    set(&mut css, "--dialog-size", &size_var("dialog-size", &size));
    let class = styles.classes(
        "root",
        &join(&[classes::paper::ROOT, classes::dialog::ROOT]),
    );
    view! {<div class=class role="dialog" hidden=move||!opened.get() style=styles.css("root",&css)>
        {on_close.map(|f|view!{<CloseButton attr:aria-label="Close" styles=Styles::default().class("root",classes::dialog::CLOSE_BUTTON)
            on:click=move|_|f.run(())/>})}
        {children()}
    </div>}
}
