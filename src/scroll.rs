use crate::{
    AccordionChevron,
    classes::{scroll_area as area, scroller as sc, unstyled_button},
    dom::{self, Drag},
    theme::*,
};
use leptos::prelude::*;
use std::time::Duration;
use web_sys::{Element, PointerEvent, ScrollBehavior, ScrollToOptions};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollPosition {
    pub x: i32,
    pub y: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Metrics {
    pos: ScrollPosition,
    client: [i32; 2],
    scroll: [i32; 2],
    rtl: bool,
}
impl Metrics {
    fn read(el: &Element) -> Self {
        Self {
            pos: ScrollPosition {
                x: el.scroll_left(),
                y: el.scroll_top(),
            },
            client: [el.client_width(), el.client_height()],
            scroll: [el.scroll_width(), el.scroll_height()],
            rtl: dom::rtl(el),
        }
    }
    fn max(self, i: usize) -> i32 {
        (self.scroll[i] - self.client[i]).max(0)
    }
    fn current(self, i: usize) -> i32 {
        if i == 1 { self.pos.y } else { self.pos.x.abs() }
    }
    fn edges(self) -> [bool; 4] {
        let start = self.current(0) == 0;
        let end = self.current(0) >= self.max(0);
        [
            self.pos.y <= 0,
            self.pos.y >= self.max(1),
            if self.rtl { end } else { start },
            if self.rtl { start } else { end },
        ]
    }
    fn thumb(self, i: usize) -> (f64, f64) {
        let len = f64::from(self.client[i]);
        let thumb = (len * len / f64::from(self.scroll[i].max(1)))
            .max(18.)
            .min(len);
        let offset = f64::from(self.current(i)) * (len - thumb) / f64::from(self.max(i).max(1));
        (thumb, if i == 0 && self.rtl { -offset } else { offset })
    }
}

type DivRef = NodeRef<leptos::html::Div>;
fn measurements(
    viewport: DivRef,
    content: DivRef,
    start: Option<ScrollPosition>,
) -> RwSignal<Metrics> {
    let metrics = RwSignal::new(Metrics::default());
    Effect::new(move |_| {
        let (Some(v), Some(c)) = (viewport.get(), content.get()) else {
            return;
        };
        if let Some(pos) = start {
            v.set_scroll_left(pos.x);
            v.set_scroll_top(pos.y);
        }
        let el = v.clone();
        let refresh = move || {
            let next = Metrics::read(&el);
            if metrics.get_untracked() != next {
                metrics.set(next);
            }
        };
        refresh();
        dom::observe(&[&v, &c], refresh.clone());
        dom::watch_children(&c, refresh);
    });
    metrics
}

#[derive(Clone, Copy)]
struct ScrollState {
    viewport: DivRef,
    metrics: RwSignal<Metrics>,
    hovered: RwSignal<bool>,
    scrolling: RwSignal<bool>,
    kind: &'static str,
    position: &'static str,
    enabled: [bool; 2],
}
impl ScrollState {
    fn visible(self, i: usize) -> bool {
        self.enabled[i]
            && match self.kind {
                "never" => false,
                "always" => true,
                "auto" => self.metrics.get().max(i) > 0,
                "scroll" => self.scrolling.get() && self.metrics.get().max(i) > 0,
                _ => (self.hovered.get() || self.scrolling.get()) && self.metrics.get().max(i) > 0,
            }
    }
    fn bar(self, i: usize, styles: &Styles) -> AnyView {
        let vertical = i == 1;
        let orient = if vertical { "vertical" } else { "horizontal" };
        let bar = styles.classes("scrollbar", area::SCROLLBAR);
        let thumb = styles.classes("thumb", area::THUMB);
        let css = styles.css("scrollbar", "position:absolute");
        let base = styles.css("thumb", "");
        let drag = Drag::new(
            Signal::default(),
            move |p| {
                if let Some(v) = self.viewport.get_untracked() {
                    let m = self.metrics.get_untracked();
                    let (thumb, _) = m.thumb(i);
                    let len = f64::from(m.client[i]);
                    let ratio = if vertical { p.y } else { p.ratio(false) };
                    let pos = ((len * ratio - thumb / 2.) / (len - thumb).max(1.)).clamp(0., 1.)
                        * f64::from(m.max(i));
                    let pos = pos.round() as i32;
                    if vertical {
                        v.set_scroll_top(pos);
                    } else {
                        v.set_scroll_left(if m.rtl { -pos } else { pos });
                    }
                }
            },
            None,
        );
        let style = move || {
            let m = self.metrics.get();
            let (length, offset) = m.thumb(i);
            let (axis, dimension) = if vertical {
                ("Y", "height")
            } else {
                ("X", "width")
            };
            let opacity = if m.max(i) > 0 && self.visible(i) {
                1
            } else {
                0
            };
            format!(
                "{base};--thumb-opacity:{opacity};{dimension}:{length}px;transform:translate{axis}({offset}px)"
            )
        };
        let mounted = Memo::new(move |_| {
            self.enabled[i]
                && (matches!(self.kind, "always" | "never") || self.metrics.get().max(i) > 0)
        });
        (move||mounted.get().then(||view!{
            <div node_ref=drag.node class=bar.clone() style=css.clone() data-orientation=orient data-mantine-scrollbar="true"
                data-state=move||(self.kind!="never").then_some(if self.visible(i)||drag.active.get().is_some(){"visible"}else{"hidden"})
                data-hidden=flag(self.kind=="never")
                data-vertical-scrollbar-position=(!self.position.is_empty()).then_some(self.position)
                on:pointerdown=move|e|drag.down(e) on:pointermove=move|e|drag.moved(e,false)
                on:pointerup=move|e|drag.end(e) on:lostpointercapture=move|e|drag.end(e)
                on:wheel=move|e|{
                    if let Some(v)=self.viewport.get_untracked(){
                        e.prevent_default();
                        if vertical{v.set_scroll_top(v.scroll_top()+e.delta_y().round() as i32);}
                        else{v.set_scroll_left(v.scroll_left()+(e.delta_x()+e.delta_y()).round() as i32);}
                    }
                }>
                {(self.kind!="never").then(||view!{<div class=thumb.clone() style=style.clone() data-state="visible"></div>})}
            </div>
        })).into_any()
    }
}

macro_rules! scroll_area {
    ($name:ident,$autosize:expr)=>{
        #[component]
        pub fn $name(
            #[prop(optional)]viewport_ref:Option<DivRef>,
            #[prop(optional,into)]width:String,
            #[prop(optional,into)]height:String,
            #[prop(optional,into)]max_width:String,
            #[prop(optional,into)]max_height:String,
            #[prop(default="hover")]kind:&'static str,
            #[prop(default="xy")]scrollbars:&'static str,
            #[prop(default="")]offset_scrollbars:&'static str,
            #[prop(default="")]vertical_scrollbar_position:&'static str,
            #[prop(optional,into)]scrollbar_size:String,
            #[prop(default=1000)]scroll_hide_delay:u64,
            #[prop(optional,into)]overscroll_behavior:String,
            #[prop(default="")]scroll_fade:&'static str,
            #[prop(optional,into)]scroll_fade_size:String,
            #[prop(optional)]start_scroll_position:Option<ScrollPosition>,
            #[prop(optional)]on_scroll_position_change:Option<Callback<ScrollPosition>>,
            #[prop(optional)]on_overflow_change:Option<Callback<bool>>,
            #[prop(optional)]on_bottom_reached:Option<Callback<()>>,
            #[prop(optional)]on_top_reached:Option<Callback<()>>,
            #[prop(optional)]on_left_reached:Option<Callback<()>>,
            #[prop(optional)]on_right_reached:Option<Callback<()>>,
            #[prop(optional)]styles:Styles,
            children:Children
        )->impl IntoView{
            let viewport=viewport_ref.unwrap_or_default();
            let content=NodeRef::new();
            let metrics=measurements(viewport,content,start_scroll_position);
            let hovered=RwSignal::new(false);
            let scrolling=RwSignal::new(false);
            let timeout=StoredValue::new(None::<TimeoutHandle>);
            on_cleanup(move||if let Some(t)=timeout.try_get_value().flatten(){t.clear();});
            let enabled=[scrollbars.contains('x'),scrollbars.contains('y')];
            let state=ScrollState{viewport,metrics,hovered,scrolling,kind,enabled,position:vertical_scrollbar_position};
            if let Some(cb)=on_overflow_change{
                Effect::new(move|prev:Option<bool>|{
                    let m=metrics.get();
                    let overflow=m.max(0)>0||m.max(1)>0;
                    if prev.unwrap_or(false)!=overflow{cb.run(overflow);}
                    overflow
                });
            }
            let scroll=move|_|{
                if let Some(el)=viewport.get_untracked(){
                    let old=metrics.get_untracked();
                    let next=Metrics::read(&el);
                    metrics.set(next);
                    scrolling.set(true);
                    if let Some(handle)=timeout.get_value(){handle.clear();}
                    timeout.set_value(set_timeout_with_handle(move||{scrolling.try_set(false);},Duration::from_millis(scroll_hide_delay)).ok());
                    if let Some(cb)=on_scroll_position_change{cb.run(next.pos);}
                    for (i,cb) in [on_top_reached,on_bottom_reached,on_left_reached,on_right_reached].into_iter().enumerate(){
                        if let Some(cb)=cb&&next.edges()[i]&&!old.edges()[i]{cb.run(());}
                    }
                }
            };
            let mut size=String::new();
            for (prop,val) in [("width",width),("height",height),("max-width",max_width),("max-height",max_height)]{set(&mut size,prop,&length(&val));}
            let mut vars=if $autosize{String::new()}else{size.clone()};
            set(&mut vars,"--scrollarea-scrollbar-size",&length(&scrollbar_size));
            set(&mut vars,"--scrollarea-fade-size",&length(&scroll_fade_size));
            if !overscroll_behavior.is_empty(){
                let behavior=match scrollbars{"x"=>format!("{overscroll_behavior} auto"),"y"=>format!("auto {overscroll_behavior}"),_=>overscroll_behavior};
                set(&mut vars,"--scrollarea-over-scroll-behavior",&behavior);
            }
            let styles=styles.resolve("ScrollArea");
            let overflow=enabled.map(|on|if on{"scroll"}else{"hidden"});
            let viewport_css=format!("overflow-x:{};overflow-y:{}",overflow[0],overflow[1]);
            let fade=move|axis:char,edge:usize|flag(scroll_fade.contains(axis)&&!metrics.get().edges()[edge]);
            let corner=move||state.visible(0)&&state.visible(1);
            let offset=move||if corner(){"var(--scrollarea-scrollbar-size)"}else{"0px"};
            let corner_class=styles.classes("corner",area::CORNER);
            let root=view!{<div class=styles.classes("root",area::ROOT) style=styles.css("root",&vars)
                data-autosize=flag($autosize) style:--sa-corner-width=offset style:--sa-corner-height=offset
                on:pointerenter=move|_|hovered.set(true) on:pointerleave=move|_|hovered.set(false)>
                <div node_ref=viewport class=styles.classes("viewport",area::VIEWPORT) style=styles.css("viewport",&viewport_css)
                    data-scrollarea-viewport="true" data-scrollbars=scrollbars data-offset-scrollbars=(!offset_scrollbars.is_empty()).then_some(offset_scrollbars)
                    data-vertical-scrollbar-position=(!vertical_scrollbar_position.is_empty()).then_some(vertical_scrollbar_position)
                    data-horizontal-hidden=move||flag(offset_scrollbars=="present"&&metrics.get().max(0)==0)
                    data-vertical-hidden=move||flag(offset_scrollbars=="present"&&metrics.get().max(1)==0)
                    data-scroll-fade=(!scroll_fade.is_empty()).then_some(scroll_fade)
                    data-fade-top=move||fade('y',0) data-fade-bottom=move||fade('y',1)
                    data-fade-left=move||fade('x',2) data-fade-right=move||fade('x',3) on:scroll=scroll>
                    <div class=styles.classes("content",area::CONTENT) style=styles.css("content","") node_ref=content>{children()}</div>
                </div>
                {state.bar(0,&styles)}{state.bar(1,&styles)}
                {move||corner().then(||view!{<div class=corner_class.clone() style="position:absolute;bottom:0;inset-inline-end:0;width:var(--sa-corner-width);height:var(--sa-corner-height)"></div>})}
            </div>};
            if $autosize{
                view!{<div style=format!("display:flex;overflow:hidden;{size}")><div style="display:flex;flex-direction:column;flex:1;overflow:hidden;min-width:0;min-height:0">{root}</div></div>}.into_any()
            }else{root.into_any()}
        }
    }
}
scroll_area!(ScrollArea, false);
scroll_area!(ScrollAreaAutosize, true);

#[component]
pub fn NativeScrollArea(
    #[prop(optional)] viewport_ref: Option<DivRef>,
    #[prop(optional, into)] max_height: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let mut css = String::from("overflow:auto");
    set(&mut css, "max-height", &length(&max_height));
    view! {<div node_ref=viewport_ref.unwrap_or_default() class=styles.classes("root","") style=styles.css("root",&css)>{children()}</div>}
}

#[component]
pub fn Scroller(
    #[prop(default = 200.)] scroll_amount: f64,
    #[prop(optional, into)] control_size: String,
    #[prop(optional, into)] edge_gradient_color: String,
    #[prop(default = true)] draggable: bool,
    #[prop(optional)] show_start_control: bool,
    #[prop(optional)] show_end_control: bool,
    #[prop(optional, into)] start_control_icon: Option<ViewFnOnce>,
    #[prop(optional, into)] end_control_icon: Option<ViewFnOnce>,
    #[prop(default="Scroll left".into(),into)] start_label: String,
    #[prop(default="Scroll right".into(),into)] end_label: String,
    #[prop(optional)] viewport_ref: Option<DivRef>,
    #[prop(optional)] on_scroll_position_change: Option<Callback<i32>>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let styles = styles.resolve("Scroller");
    let viewport = viewport_ref.unwrap_or_default();
    let content = NodeRef::new();
    let metrics = measurements(viewport, content, None);
    let mut vars = String::new();
    set(&mut vars, "--scroller-control-size", &length(&control_size));
    if !edge_gradient_color.is_empty() {
        set(
            &mut vars,
            "--scroller-background-color",
            &crate::color(&edge_gradient_color),
        );
    }
    let control = |end: bool, label: String, icon: Option<ViewFnOnce>| {
        let hidden = move || {
            let m = metrics.get();
            if end {
                !show_end_control && m.current(0) >= m.max(0)
            } else {
                !show_start_control && m.current(0) == 0
            }
        };
        let step = move |_| {
            if let Some(el) = viewport.get_untracked() {
                let opts = ScrollToOptions::new();
                opts.set_left(if end != dom::rtl(&el) {
                    scroll_amount
                } else {
                    -scroll_amount
                });
                opts.set_behavior(ScrollBehavior::Smooth);
                el.scroll_by_with_scroll_to_options(&opts);
            }
        };
        let icon = icon.map(ViewFnOnce::run).unwrap_or_else(|| {
            view! {<AccordionChevron attr:class=styles.classes("chevron",sc::CHEVRON)/>}.into_any()
        });
        view! {<button type="button" class=styles.classes("control",&join(&["mantine-focus-auto",sc::CONTROL,unstyled_button::ROOT])) style=styles.css("control","")
        data-position=if end{"end"}else{"start"} aria-label=label data-hidden=move||flag(hidden()) tabindex=move||if hidden(){-1}else{0}
        on:click=step>{icon}</button>}
    };
    let drag = StoredValue::new(None::<(i32, i32, i32)>);
    let down = move |e: PointerEvent| {
        if draggable
            && e.is_primary()
            && e.button() == 0
            && e.pointer_type() != "touch"
            && let Some(el) = viewport.get_untracked()
        {
            drag.set_value(Some((e.pointer_id(), e.client_x(), el.scroll_left())));
        }
    };
    let moved = move |e: PointerEvent| {
        if let Some((id, x, start)) = drag.get_value()
            && id == e.pointer_id()
            && (e.client_x() - x).abs() > 3
            && let Some(el) = viewport.get_untracked()
        {
            let _ = el.set_pointer_capture(id);
            el.set_scroll_left(start + x - e.client_x());
        }
    };
    view! {<div class=styles.classes("root",sc::ROOT) style=styles.css("root",&vars)>
        {control(false,start_label,start_control_icon)}
        <div node_ref=viewport class=styles.classes("container",sc::CONTAINER) style=styles.css("container","") role="presentation"
            data-draggable=flag(draggable) on:pointerdown=down on:pointermove=moved
            on:pointerup=move|_|drag.set_value(None) on:pointercancel=move|_|drag.set_value(None)
            on:scroll=move|_|if let Some(el)=viewport.get_untracked(){
                let m=Metrics::read(&el);
                metrics.set(m);if let Some(f)=on_scroll_position_change{f.run(m.pos.x);}
            }>
            <div node_ref=content class=styles.classes("content",sc::CONTENT) style=styles.css("content","")>{children()}</div>
        </div>
        {control(true,end_label,end_control_icon)}
    </div>}
}
