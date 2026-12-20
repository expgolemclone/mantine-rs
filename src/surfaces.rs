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
    view! {<div class=styles.classes("root",classes::paper::ROOT) style=styles.css("root",&css) data-with-border=flag(with_border)>{children()}</div>}
}

#[component]
pub fn Overlay(
    #[prop(optional, into)] color: String,
    #[prop(default = 0.6)] opacity: f32,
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
        alpha(if color.is_empty() { "#000" } else { &color }, opacity)
    } else {
        gradient
    };
    let mut css = format!("--overlay-bg:{bg};--overlay-z-index:{z_index};");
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

struct Surface {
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
    fn draw(self, children: Children) -> impl IntoView {
        let Self {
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
        let label_id = (!title.is_empty()).then(|| title_id.clone());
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
        let class = |part: &str, base: &str, extra: &str| {
            styles.classes(
                part,
                &join(&[
                    base.split_whitespace().next().unwrap_or_default(),
                    extra,
                    &format!("mantine-{name}-{part}"),
                ]),
            )
        };
        let close_class = class("close", base::CLOSE, "");
        let transition = if duration > 0 {
            format!("transition:opacity {duration}ms ease,transform {duration}ms ease;")
        } else {
            String::new()
        };
        sheet.push_str(&transition);
        let header=(!title.is_empty()||with_close_button).then(||view!{
            <header class=class("header",base::HEADER,header) style=styles.css("header","")>
                {(!title.is_empty()).then(||view!{<h2 class=class("title",base::TITLE,"") id=title_id style=styles.css("title","")>{title}</h2>})}
                {with_close_button.then(||view!{
                    <CloseButton styles=Styles::default().class("root",close_class) attr:aria-label="Close" on:click=move|_|on_close.run(())/>
                })}
            </header>
        });
        let overlay = with_overlay.then(|| {
            let css = styles.css(
                "overlay",
                &format!("--overlay-z-index:{z_index};{transition}"),
            );
            view! {<div class=class("overlay","",classes::overlay::ROOT) data-fixed="true" style=css
            style:opacity=move||if active.get(){"1"}else{"0"}
            on:click=move|_|if close_on_click_outside{on_close.run(());}></div>}
        });
        let disappear = move || {
            if active.get() || duration == 0 {
                "none"
            } else {
                transform
            }
        };
        let body_key = body_id.clone();
        view! {
            <dialog node_ref=reference class=styles.classes("root",root) id=key style=styles.css("root",&vars)
                data-full-screen=flag(full_screen) data-centered=flag(centered) data-lock-scroll=flag(lock_scroll)
                aria-modal="true" aria-label=move||opt(aria_label.get()) aria-labelledby=label_id aria-describedby=body_key
                on:cancel=move|ev:web_sys::Event|{
                    ev.prevent_default();
                    if close_on_escape{on_close.run(());}
                }>
                <style>"dialog.mantine-Drawer-root::backdrop,dialog.mantine-Modal-root::backdrop{background:transparent}html:has(dialog[data-lock-scroll]:modal){overflow:hidden}@media(prefers-reduced-motion:reduce){dialog:modal [data-reduce-motion]{transition:none!important}}"</style>
                {overlay}
                <div class=class("inner",base::INNER,inner) style=styles.css("inner","")>
                    <section class=class("content",base::CONTENT,&join(&[content,classes::paper::ROOT]))
                        style=styles.css("content",&sheet) data-modal-content=flag(!is_drawer)
                        style:transform=disappear style:opacity=move||if is_drawer||active.get(){"1"}else{"0"}
                        data-reduce-motion="true" data-full-screen=flag(full_screen)>
                        {header}
                        <div class=class("body",base::BODY,"") id=body_id style=styles.css("body","")>{children()}</div>
                    </section>
                </div>
            </dialog>
        }
    }
}

macro_rules! surface {
    ($name:ident, $position:expr $(,$side:ident)?)=>{
        #[component]
        pub fn $name(
            #[prop(into)] opened:Signal<bool>,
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
            Surface{opened,on_close,on_open,title,aria_label,position:$position,size,padding,radius,shadow,offset,z_index,duration,
                with_close_button,with_overlay,close_on_escape,close_on_click_outside,lock_scroll,centered,full_screen,styles}.draw(children)
        }
    };
}

surface!(Drawer, Some(position), position);
surface!(Modal, None);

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
