use crate::{
    Carousel, FocusTrap, FocusTrapInitialFocus, OptionalPortal, VisuallyHidden,
    classes::{lightbox as css, unstyled_button},
    dom,
    theme::*,
};
use gloo_events::{EventListener, EventListenerOptions};
use leptos::{context::Provider, prelude::*};
use std::collections::BTreeMap;
use wasm_bindgen::JsCast;
use web_sys::{Element, KeyboardEvent, PointerEvent};

#[derive(Clone, Default)]
pub struct LightboxTrack {
    pub src: String,
    pub kind: String,
    pub language: String,
    pub label: String,
    pub default: bool,
}
#[derive(Clone, Default)]
pub enum LightboxMedia {
    #[default]
    Image,
    Video {
        auto_play: bool,
        tracks: Vec<LightboxTrack>,
    },
    Custom(Callback<Signal<bool>, AnyView>),
}

#[derive(Clone, Default)]
pub struct LightboxItem {
    pub media: LightboxMedia,
    pub src: String,
    pub srcset: String,
    pub sizes: String,
    pub alt: String,
    pub caption: String,
    pub thumbnail: String,
}
impl LightboxItem {
    pub fn image(src: impl Into<String>, alt: impl Into<String>) -> Self {
        Self {
            src: src.into(),
            alt: alt.into(),
            ..Default::default()
        }
    }
    pub fn video(
        src: impl Into<String>,
        label: impl Into<String>,
        poster: impl Into<String>,
    ) -> Self {
        Self {
            src: src.into(),
            alt: label.into(),
            thumbnail: poster.into(),
            media: LightboxMedia::Video {
                auto_play: false,
                tracks: Vec::new(),
            },
            ..Default::default()
        }
    }
    pub fn caption(mut self, text: impl Into<String>) -> Self {
        self.caption = text.into();
        self
    }
    pub fn thumbnail(mut self, src: impl Into<String>) -> Self {
        self.thumbnail = src.into();
        self
    }
}

#[derive(Clone, Copy)]
pub struct LightboxStore {
    pub opened: RwSignal<bool>,
    pub current_index: RwSignal<usize>,
    pub slides: RwSignal<Vec<LightboxItem>>,
    pub looping: RwSignal<bool>,
}
impl Default for LightboxStore {
    fn default() -> Self {
        Self {
            opened: RwSignal::new(false),
            current_index: RwSignal::new(0),
            slides: RwSignal::new(Vec::new()),
            looping: RwSignal::new(false),
        }
    }
}
pub fn create_lightbox() -> LightboxStore {
    LightboxStore::default()
}
pub fn use_lightbox() -> LightboxStore {
    expect_context()
}
impl LightboxStore {
    pub fn open(self, slides: Vec<LightboxItem>, index: usize) {
        self.current_index
            .set(index.min(slides.len().saturating_sub(1)));
        self.slides.set(slides);
        self.opened.set(true);
    }
    pub fn close(self) {
        self.opened.set(false);
    }
    pub fn set_index(self, index: usize) {
        self.current_index
            .set(index.min(self.slides.with_untracked(Vec::len).saturating_sub(1)));
    }
    pub fn next(self) {
        self.step(true);
    }
    pub fn previous(self) {
        self.step(false);
    }
    fn step(self, forward: bool) {
        let n = self.slides.with_untracked(Vec::len);
        if n < 2 {
            return;
        }
        let index = self.current_index.get_untracked().min(n - 1);
        self.set_index(match (forward, self.looping.get_untracked()) {
            (true, true) if index + 1 == n => 0,
            (false, true) if index == 0 => n - 1,
            (true, _) => index + 1,
            _ => index.saturating_sub(1),
        });
    }
}

#[derive(Clone)]
pub struct LightboxLabels {
    pub gallery: String,
    pub slides: String,
    pub previous: String,
    pub next: String,
    pub close: String,
    pub download: String,
    pub enter_fullscreen: String,
    pub exit_fullscreen: String,
    pub show_thumbnails: String,
    pub hide_thumbnails: String,
    pub slide: fn(usize, usize) -> String,
    pub thumbnail: fn(usize) -> String,
}
impl Default for LightboxLabels {
    fn default() -> Self {
        Self {
            gallery: "Gallery".into(),
            slides: "Slides".into(),
            previous: "Previous slide".into(),
            next: "Next slide".into(),
            close: "Close".into(),
            download: "Download".into(),
            enter_fullscreen: "Enter fullscreen".into(),
            exit_fullscreen: "Exit fullscreen".into(),
            show_thumbnails: "Show thumbnails".into(),
            hide_thumbnails: "Hide thumbnails".into(),
            slide: |index, n| format!("Slide {index} of {n}"),
            thumbnail: |i| format!("Go to slide {i}"),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Zoom {
    scale: f64,
    x: f64,
    y: f64,
}
impl Default for Zoom {
    fn default() -> Self {
        Self {
            scale: 1.,
            x: 0.,
            y: 0.,
        }
    }
}
#[derive(Clone, Copy)]
struct Gallery {
    store: LightboxStore,
    styles: StoredValue<Styles>,
    labels: StoredValue<LightboxLabels>,
    root: NodeRef<leptos::html::Div>,
    with_zoom: bool,
    with_thumbnails: bool,
    with_fullscreen: bool,
    with_download: bool,
    thumbnails: RwSignal<bool>,
    fullscreen: RwSignal<bool>,
    zoom: RwSignal<Zoom>,
    dragging: RwSignal<bool>,
    max_scale: f64,
    transition: u32,
    slide_transition: bool,
    close_outside: bool,
    swipe_down: bool,
    on_close: Option<Callback<()>>,
}
impl Gallery {
    fn class(self, key: &str, base: &str) -> String {
        self.styles.with_value(|s| s.classes(key, base))
    }
    fn css(self, key: &str, base: &str) -> String {
        self.styles.with_value(|s| s.css(key, base))
    }
    fn close(self) {
        if self.fullscreen.get_untracked() {
            document().exit_fullscreen();
        }
        self.store.close();
        if let Some(cb) = self.on_close {
            cb.run(());
        }
    }
    fn toggle_fullscreen(self) {
        if !self.with_fullscreen {
            return;
        }
        if self.fullscreen.get_untracked() {
            document().exit_fullscreen();
        } else if let Some(el) = self.root.get_untracked() {
            let _ = el.request_fullscreen();
        }
    }
    fn toggle_thumbnails(self) {
        if !self.with_thumbnails {
            return;
        }
        if self.thumbnails.get_untracked()
            && let Some(el) = self.root.get_untracked()
            && document().active_element().is_some_and(|node| {
                node.closest("[data-lightbox-thumbnails]")
                    .ok()
                    .flatten()
                    .is_some()
            })
        {
            dom::focus(&el);
        }
        self.thumbnails.update(|v| *v = !*v);
    }
    fn update_zoom(self, mut z: Zoom) {
        if !self.with_zoom {
            return;
        }
        let Some(img) = self.root.get_untracked().and_then(|node| {
            node.query_selector("[data-lightbox-slide]:not([inert]) img[data-zoom-enabled]")
                .ok()
                .flatten()
        }) else {
            return;
        };
        z.scale = z.scale.clamp(1., self.max_scale);
        let max_x = (f64::from(img.client_width()) * (z.scale - 1.) / 2.).max(0.);
        let max_y = (f64::from(img.client_height()) * (z.scale - 1.) / 2.).max(0.);
        z.x = z.x.clamp(-max_x, max_x);
        z.y = z.y.clamp(-max_y, max_y);
        self.zoom.set(z);
    }
    fn toggle_zoom(self) {
        let zoom = self.zoom.get_untracked();
        if zoom.scale > 1. {
            self.zoom.set(Zoom::default());
        } else {
            let scale = self.max_scale.min(2.);
            self.update_zoom(Zoom {
                scale,
                ..Default::default()
            });
        }
    }
    fn key(self, e: &KeyboardEvent) {
        if e.default_prevented() || e.is_composing() || e.ctrl_key() || e.meta_key() || e.alt_key()
        {
            return;
        }
        if let Some(el)=e.target().and_then(|v|v.dyn_into::<Element>().ok())&&
            el.closest("input,textarea,select,[contenteditable]:not([contenteditable=false]),video,audio,[data-lightbox-slide] :is(button,a[href],[role=button],[role=link],[role=checkbox],[role=radio],[role=menuitem],[role=option],[role=slider],[role=spinbutton],[role=switch],[role=tab],[role=textbox],[role=combobox],[role=listbox],[role=menu],[role=menubar],[role=tablist],[role=tree],[role=treeitem],[role=grid],[role=gridcell])").ok().flatten().is_some(){return;}
        let key = e.key();
        let mut z = self.zoom.get_untracked();
        if z.scale > 1. && key.starts_with("Arrow") {
            match key.as_str() {
                "ArrowRight" => z.x -= 50.,
                "ArrowLeft" => z.x += 50.,
                "ArrowUp" => z.y += 50.,
                "ArrowDown" => z.y -= 50.,
                _ => return,
            }
            self.update_zoom(z);
        } else {
            match key.as_str() {
                "ArrowLeft" | "ArrowRight" => {
                    let rtl = self.root.get_untracked().is_some_and(|v| dom::rtl(&v));
                    self.store.step((key == "ArrowRight") != rtl);
                }
                "f" | "F" if self.with_fullscreen => self.toggle_fullscreen(),
                "z" | "Z" if self.with_zoom => self.toggle_zoom(),
                "t" | "T" if self.with_thumbnails => self.toggle_thumbnails(),
                _ => return,
            }
        }
        e.prevent_default();
    }
}

#[component]
pub fn LightboxCloseButton() -> impl IntoView {
    let ctx = expect_context::<Gallery>();
    view! {<crate::CloseButton size="lg" variant="subtle" styles=Styles::default().class("root",ctx.class("closeButton",css::CLOSE_BUTTON))
    attr:aria-label=ctx.labels.get_value().close on:click=move|_|ctx.close()/>}
}

#[component]
pub fn LightboxToolbar(
    #[prop(optional, into)] left_section: Option<ViewFnOnce>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_context::<Gallery>();
    let store = ctx.store;
    let class = StoredValue::new(ctx.class(
        "toolbarButton",
        &join(&[
            "mantine-focus-auto",
            unstyled_button::ROOT,
            css::TOOLBAR_BUTTON,
        ]),
    ));
    let labels = ctx.labels;
    let icon = |path: &'static str| view! {<svg viewBox="0 0 24 24" width="20" height="20" fill="currentColor" aria-hidden="true"><path d=path/></svg>};
    let button = move |label: Signal<String>, path: Signal<&'static str>, cb: Callback<()>| {
        view! {
            <button type="button" class=class.get_value() data-reduce-motion="true" aria-label=move||label.get() on:click=move|_|cb.run(())>
                <svg viewBox="0 0 24 24" width="20" height="20" fill="currentColor" aria-hidden="true"><path d=move||path.get()/></svg>
            </button>
        }
    };
    let right=children.map(|c|c()).unwrap_or_else(||view!{
        {ctx.with_thumbnails.then(||button(Signal::derive(move||if ctx.thumbnails.get(){labels.get_value().hide_thumbnails}else{labels.get_value().show_thumbnails}),
            "M3 3h8v8H3V3zm0 10h8v8H3v-8zm10-10h8v8h-8V3zm0 10h8v8h-8v-8z".into(),Callback::new(move|_|ctx.toggle_thumbnails())))}
        {ctx.with_fullscreen.then(||button(Signal::derive(move||if ctx.fullscreen.get(){labels.get_value().exit_fullscreen}else{labels.get_value().enter_fullscreen}),
            Signal::derive(move||if ctx.fullscreen.get(){"M9 3v6H3V7h4V3h2zm6 0h2v4h4v2h-6V3zM3 15h6v6H7v-4H3v-2zm12 0h6v2h-4v4h-2v-6z"}
                else{"M3 3h6v2H5v4H3V3zm12 0h6v6h-2V5h-4V3zM3 15h2v4h4v2H3v-6zm18 0v6h-6v-2h4v-4h2z"}),Callback::new(move|_|ctx.toggle_fullscreen())))}
        {move||{
            let src=store.slides.with(|v|v.get(store.current_index.get()).filter(|item|!matches!(item.media,LightboxMedia::Custom(_))).map(|s|s.src.clone()));
            src.filter(|s|ctx.with_download&&!s.is_empty()&&web_sys::Url::new_with_base(s,&window().location().href().unwrap_or_default()).is_ok_and(|u|matches!(u.protocol().as_str(),"blob:"|"http:"|"https:"|"data:"))).map(|src|view!{
                <a class=class.get_value() download="" href=src aria-label=labels.get_value().download rel="noopener" data-reduce-motion="true">
                    {icon("M12 16l-6-6h4V4h4v6h4l-6 6zm-8 2h16v2H4v-2z")}
                </a>
            })
        }}
        {button(labels.get_value().close.into(),"M18.3 5.7a1 1 0 0 0-1.4 0L12 10.6 7.1 5.7a1 1 0 0 0-1.4 1.4L10.6 12l-4.9 4.9a1 1 0 1 0 1.4 1.4L12 13.4l4.9 4.9a1 1 0 0 0 1.4-1.4L13.4 12l4.9-4.9a1 1 0 0 0 0-1.4z".into(),Callback::new(move|_|ctx.close()))}
    }.into_any());
    view! {<div class=ctx.class("toolbar",css::TOOLBAR) style=ctx.css("toolbar","")>
        <div class=ctx.class("toolbarGroup",css::TOOLBAR_GROUP)>{left_section.map(ViewFnOnce::run)}</div>
        <span class=ctx.class("counter",css::COUNTER) aria-hidden="true">{move||{
            let n=store.slides.with(Vec::len);(n>0).then(||format!("{} / {n}",store.current_index.get()+1))
        }}</span>
        <div class=ctx.class("toolbarGroup",css::TOOLBAR_GROUP)>{right}</div>
    </div>}
}

#[component]
pub fn LightboxNavigation() -> impl IntoView {
    let ctx = expect_context::<Gallery>();
    let store = ctx.store;
    let button = |next: bool, label: String| {
        let inactive = move || {
            let n = store.slides.with(Vec::len);
            n <= 1
                || !store.looping.get()
                    && if next {
                        store.current_index.get() + 1 >= n
                    } else {
                        store.current_index.get() == 0
                    }
        };
        view! {<button type="button" class=ctx.class("navigationButton",&join(&["mantine-focus-auto",unstyled_button::ROOT,css::NAVIGATION_BUTTON]))
            data-reduce-motion="true" aria-label=label aria-disabled=move||flag(inactive()) data-inactive=move||flag(inactive())
            tabindex=move||if inactive(){-1}else{0} on:click=move|_|store.step(next)>
            <svg class="mantine-rotate-rtl" viewBox="0 0 24 24" width="36" height="36" fill="none" stroke="currentColor"
                stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d=if next{"m9 18 6-6-6-6"}else{"m15 18-6-6 6-6"}/>
            </svg>
        </button>}
    };
    let labels = ctx.labels.get_value();
    view! {<div class=ctx.class("navigation",css::NAVIGATION) style=ctx.css("navigation","")>{button(false,labels.previous)}{button(true,labels.next)}</div>}
}
#[component]
pub fn LightboxCaption(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    let ctx = expect_context::<Gallery>();
    let store = ctx.store;
    let class = ctx.class("caption", css::CAPTION);
    let style = ctx.css("caption", "");
    if let Some(children) = children {
        view! {<div class=class style=style data-reduce-motion="true">{children()}</div>}.into_any()
    } else {
        (move||store.slides.with(|v|v.get(store.current_index.get()).and_then(|s|opt(s.caption.clone()))).map(|text|view!{
        <div class=class.clone() style=style.clone() data-reduce-motion="true">{text}</div>
    })).into_any()
    }
}

#[component]
pub fn LightboxThumbnails() -> impl IntoView {
    let ctx = expect_context::<Gallery>();
    let store = ctx.store;
    let node = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        let index = store.current_index.get();
        if let Some(root) = node.get()
            && let Some(el) = root.children().item(index as u32)
        {
            let opts = web_sys::ScrollIntoViewOptions::new();
            opts.set_block(web_sys::ScrollLogicalPosition::Nearest);
            opts.set_inline(web_sys::ScrollLogicalPosition::Center);
            el.scroll_into_view_with_scroll_into_view_options(&opts);
        }
    });
    move || {
        (ctx.with_thumbnails&&ctx.thumbnails.get()).then(||{
        let items=store.slides.with(|slides|slides.iter().enumerate().map(|(index,item)|{
            let active=move||store.current_index.get()==index;
            let src=if item.thumbnail.is_empty()&&matches!(item.media,LightboxMedia::Image){item.src.clone()}else{item.thumbnail.clone()};
            view!{<button type="button" class=ctx.class("thumbnail",&join(&["mantine-focus-auto",css::THUMBNAIL]))
                aria-label=(ctx.labels.get_value().thumbnail)(index+1) data-active=move||flag(active())
                aria-current=move||flag(active()) data-reduce-motion="true" on:click=move|_|store.set_index(index)>
                {if src.is_empty(){(index+1).into_any()}else{view!{<img class=ctx.class("thumbnailImage",css::THUMBNAIL_IMAGE)
                    src=src alt="" loading="lazy" draggable="false"/>}.into_any()}}
            </button>}
        }).collect_view());
        view!{<div class=ctx.class("thumbnails",css::THUMBNAILS) data-lightbox-thumbnails="true">
            <div class=ctx.class("thumbnailsViewport",css::THUMBNAILS_VIEWPORT) style="overflow-x:auto;scrollbar-width:none">
                <div node_ref=node class=ctx.class("thumbnailsContainer",css::THUMBNAILS_CONTAINER)>{items}</div>
            </div>
        </div>}
    })
    }
}

fn image(ctx: Gallery, slide: LightboxItem, active: Signal<bool>) -> AnyView {
    let node = NodeRef::<leptos::html::Img>::new();
    let zoom = ctx.zoom;
    let enabled = move || ctx.with_zoom && active.get();
    let zoomed = move || enabled() && zoom.get().scale > 1.;
    let pointers = StoredValue::new(BTreeMap::<i32, (f64, f64)>::new());
    let moved = StoredValue::new(false);
    let touch = StoredValue::new(false);
    let pinch = |map: &BTreeMap<i32, (f64, f64)>| {
        let mut points = map.values();
        let (a, b) = (points.next()?, points.next()?);
        Some((a.0 - b.0).hypot(a.1 - b.1))
    };
    let end = move |e: PointerEvent| {
        pointers.update_value(|v| {
            v.remove(&e.pointer_id());
        });
        if pointers.with_value(BTreeMap::is_empty) {
            ctx.dragging.set(false);
        }
    };
    view!{<img node_ref=node class=ctx.class("slideImage",css::SLIDE_IMAGE) src=slide.src alt=slide.alt
        srcset=opt(slide.srcset) sizes=opt(slide.sizes) loading=move||if active.get(){"eager"}else{"lazy"}
        draggable="false" data-reduce-motion="true" data-zoom-enabled=move||flag(enabled())
        data-zoomed=move||flag(zoomed()) data-dragging=move||flag(active.get()&&ctx.dragging.get())
        style:transform=move||if zoomed(){let z=zoom.get();format!("translate3d({}px,{}px,0) scale({})",z.x,z.y,z.scale)}else{"none".into()}
        on:click=move|e|{
            if enabled()&&e.detail()<=1&&!moved.get_value()&&!touch.get_value(){ctx.toggle_zoom();}
        }
        on:dblclick=move|_|if enabled()&&touch.get_value(){ctx.toggle_zoom();}
        on:wheel=move|e|{
            if !enabled()||e.delta_y()==0.{return;}
            e.prevent_default();
            let mut z=zoom.get_untracked();
            let scale=(z.scale-e.delta_y().signum()*0.2).clamp(1.,ctx.max_scale);
            if let Some(img)=node.get_untracked(){
                let r=img.get_bounding_client_rect();
                let offset=1.-scale/z.scale;
                z.x+=(f64::from(e.client_x())-r.left()-r.width()/2.)*offset;
                z.y+=(f64::from(e.client_y())-r.top()-r.height()/2.)*offset;
            }
            z.scale=scale;
            ctx.update_zoom(z);
        }
        on:pointerdown=move|e:PointerEvent|{
            if !enabled()||e.button()!=0{return;}
            touch.set_value(e.pointer_type()=="touch");
            if pointers.with_value(BTreeMap::is_empty){moved.set_value(false);}
            pointers.update_value(|v|{v.insert(e.pointer_id(),(e.client_x() as f64,e.client_y() as f64));});
            if zoomed()||pointers.with_value(BTreeMap::len)>1{
                e.stop_propagation();if let Some(el)=node.get_untracked(){let _=el.set_pointer_capture(e.pointer_id());}
            }
        }
        on:pointermove=move|e:PointerEvent|{
            if !enabled(){return;}
            let current=(e.client_x() as f64,e.client_y() as f64);
            let mut z=zoom.get_untracked();
            let mut pan=false;
            pointers.update_value(|map|{
                let former=pinch(map);
                let Some(previous)=map.get(&e.pointer_id()).copied()else{return};
                let (dx,dy)=(current.0-previous.0,current.1-previous.1);
                if !moved.get_value()&&dx.hypot(dy)<4.{return;}
                moved.set_value(true);map.insert(e.pointer_id(),current);
                if let Some(old)=former&&old>0.{
                    z.scale*=pinch(map).unwrap_or(old)/old;pan=true;
                }else if z.scale>1.{z.x+=dx;z.y+=dy;pan=true;}
            });
            if pan{ctx.dragging.set(true);e.stop_propagation();ctx.update_zoom(z);}
        }
        on:pointerup=end on:pointercancel=end on:lostpointercapture=end/>}.into_any()
}

#[component]
pub fn LightboxSlide(
    index: usize,
    #[prop(optional)] slide: Option<LightboxItem>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_context::<Gallery>();
    let store = ctx.store;
    let active = Signal::derive(move || store.current_index.get() == index);
    let slide = slide
        .or_else(|| store.slides.with_untracked(|s| s.get(index).cloned()))
        .unwrap_or_default();
    let label = (ctx.labels.get_value().slide)(index + 1, store.slides.with_untracked(Vec::len));
    let content = if let Some(children) = children {
        children()
    } else {
        match slide.media {
            LightboxMedia::Custom(render) => render.run(active),
            LightboxMedia::Image => image(ctx, slide, active),
            LightboxMedia::Video { auto_play, tracks } => {
                let node = NodeRef::<leptos::html::Video>::new();
                Effect::new(move |_| {
                    if let Some(el) = node.get() {
                        if active.get() && store.opened.get() {
                            if auto_play {
                                let _ = el.play();
                            }
                        } else {
                            let _ = el.pause();
                        }
                    }
                });
                view!{<video node_ref=node class=ctx.class("slideVideo",css::SLIDE_VIDEO) src=slide.src poster=opt(slide.thumbnail)
                controls playsinline aria-label=opt(slide.alt) data-active=move||flag(active.get())>
                {tracks.into_iter().map(|t|view!{<track src=t.src kind=opt(t.kind).unwrap_or_else(||"subtitles".into())
                    srclang=t.language label=t.label default=t.default/>}).collect_view()}
            </video>}.into_any()
            }
        }
    };
    view! {<div role="group" aria-roledescription="slide" data-lightbox-slide="true" aria-label=label inert=move||!active.get()
        class=ctx.class("slide",css::SLIDE) style=ctx.css("slide","")
        on:click=move|e|if ctx.close_outside&&!e.default_prevented()&&e.target()==e.current_target(){ctx.close()}>
        {content}
    </div>}
}

#[component]
pub fn LightboxSlides(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    let ctx = expect_context::<Gallery>();
    let store = ctx.store;
    let mut styles = Styles {
        unstyled: true,
        ..Default::default()
    };
    for (part, key, class) in [
        ("root", "slides", css::SLIDES),
        ("viewport", "slidesViewport", css::SLIDES_VIEWPORT),
        ("container", "slidesContainer", css::SLIDES_CONTAINER),
    ] {
        styles = styles.class(part, ctx.class(key, class)).style(
            part,
            ctx.css(
                key,
                if part == "viewport" {
                    "touch-action:none"
                } else {
                    ""
                },
            ),
        );
    }
    let swipe = StoredValue::new(None::<(i32, i32, i32)>);
    let content = children.map(|f| f()).unwrap_or_else(|| {
        (move || {
            store
                .slides
                .get()
                .into_iter()
                .enumerate()
                .map(|(index, slide)| view! {<LightboxSlide index slide/>})
                .collect_view()
        })
        .into_any()
    });
    view! {<Carousel selected=store.current_index looping=store.looping.get_untracked() styles aria_label=ctx.labels.get_value().slides
    with_controls=false with_keyboard_events=false with_live_region=false include_gap_in_size=false duration=if ctx.slide_transition{ctx.transition}else{0}
    on:pointerdown=move|e:web_sys::PointerEvent|{
        let listen=e.pointer_type()=="touch"&&e.is_primary()&&ctx.swipe_down&&ctx.zoom.get_untracked().scale<=1.;
        swipe.set_value(listen.then_some((e.pointer_id(),e.client_x(),e.client_y())));
    }
    on:pointercancel=move|_|swipe.set_value(None)
    on:pointerup=move|e:web_sys::PointerEvent|{
        if let Some((id,x,y))=swipe.get_value()&&id==e.pointer_id()&&ctx.zoom.get_untracked().scale<=1.{
            let dy=e.client_y()-y;
            if dy>100&&dy>(e.client_x()-x).abs(){ctx.close();}
        }
        swipe.set_value(None);
    }>{content}</Carousel>}
}

#[component]
pub fn LightboxRoot(
    #[prop(optional)] store: Option<LightboxStore>,
    #[prop(optional)] slides: Option<Vec<LightboxItem>>,
    #[prop(optional)] opened: Option<RwSignal<bool>>,
    #[prop(optional)] current_index: Option<RwSignal<usize>>,
    #[prop(optional)] on_index_change: Option<Callback<usize>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional)] with_zoom: bool,
    #[prop(default = 3.)] zoom_max_scale: f64,
    #[prop(optional)] with_thumbnails: bool,
    #[prop(optional)] with_fullscreen: bool,
    #[prop(optional)] with_download: bool,
    #[prop(default = true)] with_navigation: bool,
    #[prop(default = true)] with_keyboard_events: bool,
    #[prop(default = true)] return_focus: bool,
    #[prop(default = true)] with_initial_focus_placeholder: bool,
    #[prop(default = true)] within_portal: bool,
    #[prop(default = true)] close_on_swipe_down: bool,
    #[prop(optional)] close_on_click_outside: bool,
    #[prop(optional)] looping: bool,
    #[prop(optional)] with_slide_transition: bool,
    #[prop(default = 200)] transition_duration: u32,
    #[prop(default = 400)] z_index: i32,
    #[prop(optional, into)] overlay_color: String,
    #[prop(optional)] labels: LightboxLabels,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let mut store = store
        .or_else(|| {
            if slides.is_none() && opened.is_none() {
                use_context()
            } else {
                None
            }
        })
        .unwrap_or_default();
    if let Some(slides) = slides {
        store.slides.set(slides);
    }
    if let Some(index) = current_index {
        store.current_index = index;
    }
    if let Some(opened) = opened {
        store.opened = opened;
    }
    store.looping.set(looping);
    let mut vars = format!(
        "--lightbox-z-index:{z_index};--lightbox-transition-duration:{transition_duration}ms;"
    );
    set(&mut vars, "--lightbox-overlay-color", &overlay_color);
    let styles = styles.resolve("Lightbox");
    let ctx = Gallery {
        store,
        styles: StoredValue::new(styles),
        labels: StoredValue::new(labels),
        root: NodeRef::new(),
        with_zoom,
        with_thumbnails,
        with_fullscreen,
        with_download,
        thumbnails: RwSignal::new(with_thumbnails),
        fullscreen: RwSignal::new(false),
        zoom: RwSignal::new(Zoom::default()),
        dragging: RwSignal::new(false),
        max_scale: zoom_max_scale.max(1.),
        transition: transition_duration,
        slide_transition: with_slide_transition,
        close_outside: close_on_click_outside,
        swipe_down: close_on_swipe_down,
        on_close,
    };
    Effect::new(move |last: Option<usize>| {
        let n = store.slides.with(Vec::len);
        let index = store.current_index.get();
        if index >= n && index > 0 {
            store.set_index(index);
            return index;
        }
        ctx.zoom.set(Zoom::default());
        ctx.dragging.set(false);
        if last.is_some_and(|i| i != index)
            && let Some(cb) = on_index_change
        {
            cb.run(index);
        }
        index
    });
    Effect::new(move |_| {
        if !store.opened.get() {
            ctx.thumbnails.set(with_thumbnails);
            ctx.zoom.set(Zoom::default());
            return;
        }
        StoredValue::new_local(EventListener::new_with_options(
            &document(),
            "keydown",
            EventListenerOptions::enable_prevent_default(),
            move |event| {
                let e = event.unchecked_ref::<KeyboardEvent>();
                if e.default_prevented() || e.is_composing() {
                    return;
                }
                if e.key() == "Escape" {
                    e.prevent_default();
                    ctx.close();
                } else if with_keyboard_events {
                    ctx.key(e);
                }
            },
        ));
        if with_fullscreen {
            StoredValue::new_local(EventListener::new(
                &document(),
                "fullscreenchange",
                move |_| {
                    let full = document().fullscreen_element().is_some_and(|el| {
                        ctx.root
                            .get_untracked()
                            .is_some_and(|node| node.unchecked_ref::<Element>() == &el)
                    });
                    ctx.fullscreen.set(full);
                },
            ));
            on_cleanup(move || {
                if ctx.fullscreen.try_get_untracked() == Some(true) {
                    document().exit_fullscreen();
                }
            });
        }
    });
    let (present, active) = crate::floating::transition_state(
        store.opened.into(),
        transition_duration,
        transition_duration,
        [None; 4],
    );
    let opacity = move || if active.get() { "1" } else { "0" };
    let status = move || {
        let i = store.current_index.get();
        store.slides.with(|slides| {
            slides.get(i).map(|item| {
                let mut label = (ctx.labels.get_value().slide)(i + 1, slides.len());
                if !item.alt.is_empty() {
                    label.push_str(": ");
                    label.push_str(&item.alt);
                }
                label
            })
        })
    };
    view! {<OptionalPortal within_portal>
        {let children=children.clone();let vars=vars.clone();
        view!{<Provider value=ctx><Provider value=store>
            <div class=ctx.class("root",css::ROOT) style=ctx.css("root",&vars)>
                {move||present.get().then(||{
                    let children=children.clone();
                    view!{
                        <style>"html:has([data-lightbox-open]){overflow:hidden}"</style>
                        <div class=ctx.class("overlay",css::OVERLAY) data-reduce-motion="true" style=ctx.css("overlay","transition:opacity var(--lightbox-transition-duration) ease") style:opacity=opacity></div>
                        <FocusTrap active=store.opened return_focus>
                            <div role="dialog" tabindex="-1" aria-modal="true" data-lightbox-open="true" aria-label=ctx.labels.get_value().gallery
                                class=ctx.class("content",css::CONTENT) node_ref=ctx.root style=ctx.css("content","transition:transform var(--lightbox-transition-duration) ease,opacity var(--lightbox-transition-duration) ease")
                                data-reduce-motion="true" style:opacity=opacity style:transform=move||if active.get(){"scale(1)"}else{"scale(.95)"}
                                inert=move||!store.opened.get()
                                on:click=move|e|if ctx.close_outside&&!e.default_prevented()&&e.target()==e.current_target(){ctx.close()}>
                                {with_initial_focus_placeholder.then(||view!{<FocusTrapInitialFocus/>})}
                                <VisuallyHidden attr:role="status" attr:aria-live="polite" attr:aria-atomic="true">{status}</VisuallyHidden>
                                {children.map(|c|c()).unwrap_or_else(||view!{
                                    <LightboxToolbar/><LightboxSlides/>{with_navigation.then(||view!{<LightboxNavigation/>})}
                                    <LightboxCaption/><LightboxThumbnails/>
                                }.into_any())}
                            </div>
                        </FocusTrap>
                    }
                })}
            </div>
        </Provider></Provider>}}
    </OptionalPortal>}
}
pub use LightboxRoot as Lightbox;
pub use LightboxRoot as LightboxProvider;
pub use LightboxRoot as LightboxProviderComponent;
pub use LightboxRootProps as LightboxProps;
pub use LightboxRootProps as LightboxProviderProps;
pub use LightboxRootProps as LightboxProviderComponentProps;
