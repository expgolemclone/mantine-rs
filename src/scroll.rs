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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Metrics {
    pos: [f64; 2],
    client: [i32; 2],
    scroll: [i32; 2],
    rtl: bool,
}
impl Metrics {
    fn read(el: &Element) -> Self {
        Self {
            pos: ["scrollLeft", "scrollTop"].map(|key| dom::coordinate(el, key)),
            client: [el.client_width(), el.client_height()],
            scroll: [el.scroll_width(), el.scroll_height()],
            rtl: dom::rtl(el),
        }
    }
    fn max(self, i: usize) -> i32 {
        (self.scroll[i] - self.client[i]).max(0)
    }
    fn position(self) -> ScrollPosition {
        ScrollPosition {
            x: self.pos[0].round() as i32,
            y: self.pos[1].round() as i32,
        }
    }
    fn reached(self) -> [bool; 4] {
        let [x, y] = self.pos;
        [
            y == 0.,
            y >= f64::from(self.max(1)) - 1.,
            x == 0.,
            x >= f64::from(self.max(0)) - 1.,
        ]
    }
    fn at_end(self, i: usize) -> bool {
        f64::from(self.max(i)) - self.pos[i].abs() <= 0.8
    }
    fn fade_edges(self) -> [bool; 4] {
        let start = self.pos[0] == 0.;
        let end = self.at_end(0);
        [
            self.pos[1] <= 0.,
            self.at_end(1),
            if self.rtl { end } else { start },
            if self.rtl { start } else { end },
        ]
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Track {
    thickness: i32,
    size: f64,
    start: f64,
    inner: f64,
}

impl Track {
    fn read(el: &Element, vertical: bool) -> Self {
        let style = window().get_computed_style(el).unwrap().unwrap();
        // Mantine measures scrollbar paddings in whole CSS pixels.
        let padding = |name| dom::css_px(&style, name).trunc();
        let (size, start, end) = if vertical {
            (
                el.client_height(),
                padding("padding-top"),
                padding("padding-bottom"),
            )
        } else {
            (
                el.client_width(),
                padding("padding-left"),
                padding("padding-right"),
            )
        };
        let size = f64::from(size);
        Self {
            thickness: if vertical {
                el.client_width()
            } else {
                el.client_height()
            },
            size,
            start,
            inner: (size - start - end).max(0.),
        }
    }

    fn thumb(self, m: Metrics, i: usize) -> (f64, f64) {
        let ratio = f64::from(m.client[i]) / f64::from(m.scroll[i].max(1));
        let length = (self.inner * ratio).max(18.);
        let progress = (m.pos[i].abs() / f64::from(m.max(i).max(1))).min(1.);
        (length, progress * (self.inner - length))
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
    kind: &'static str,
    position: &'static str,
    enabled: [bool; 2],
    present_only: bool,
    hovered: RwSignal<bool>,
    active: [RwSignal<bool>; 2],
    timer: [StoredValue<Option<TimeoutHandle>>; 2],
    delay: u64,
    tracks: [RwSignal<Track>; 2],
}
impl ScrollState {
    fn show(self, i: usize, hide_after: Option<u64>) {
        if let Some(timer) = self.timer[i].get_value() {
            timer.clear();
        }
        let active = self.active[i];
        active.set(true);
        self.timer[i].set_value(hide_after.and_then(|delay| {
            set_timeout_with_handle(
                move || {
                    active.try_set(false);
                },
                Duration::from_millis(delay),
            )
            .ok()
        }));
    }
    fn hover(self, enter: bool) {
        if self.kind == "hover" {
            self.show(0, (!enter).then_some(self.delay));
        }
    }
    fn bar(self, i: usize, styles: &Styles) -> AnyView {
        let vertical = i == 1;
        let orient = if vertical { "vertical" } else { "horizontal" };
        let bar = styles.classes("scrollbar", area::SCROLLBAR);
        let thumb = styles.classes("thumb", area::THUMB);
        let css = styles.css("scrollbar", "position:absolute");
        let base = styles.css("thumb", "");
        if !self.enabled[i] {
            return ().into_any();
        }
        let track = self.tracks[i];
        let grab = StoredValue::new(0.);
        let drag = Drag::new(
            Signal::default(),
            move |p| {
                if let Some(v) = self.viewport.get_untracked() {
                    let m = self.metrics.get_untracked();
                    let rail = track.get_untracked();
                    let (length, _) = rail.thumb(m, i);
                    let at = grab.get_value();
                    let start = rail.start + if at == 0. { length / 2. } else { at };
                    let max = f64::from(m.max(i));
                    let travel = rail.inner - length;
                    let pos = if travel == 0. {
                        0.
                    } else {
                        (p.offset[i] - start) * (max / travel)
                    };
                    let options = ScrollToOptions::new();
                    if vertical {
                        options.set_top(pos);
                    } else {
                        options.set_left(if m.rtl { pos - max } else { pos });
                    }
                    v.scroll_to_with_scroll_to_options(&options);
                }
            },
            None,
        );
        let down = move |e: PointerEvent| {
            if drag.active.get_untracked().is_some() {
                return;
            }
            let target: Element = event_target(&e);
            // The thumb's actual bounds include fractional padding and its CSS transform.
            grab.set_value(if target.has_attribute("data-mantine-scrollbar") {
                0.
            } else {
                dom::pointer_offset(&e, &target.get_bounding_client_rect())[i]
            });
            drag.down(e);
        };
        Effect::new(move |_| {
            if let Some(el) = drag.node.get() {
                let node = el.clone();
                let measure = move || {
                    let next = Track::read(&node, vertical);
                    if track.get_untracked() != next {
                        track.set(next);
                    }
                };
                measure();
                dom::observe(&[&el], measure);
            }
        });
        let style = move || {
            let m = self.metrics.get();
            let rail = track.get();
            let (length, offset) = rail.thumb(m, i);
            let offset = if !vertical && m.rtl { -offset } else { offset };
            let (axis, dimension) = if vertical {
                ("Y", "height")
            } else {
                ("X", "width")
            };
            let opacity = u8::from(!vertical || rail.size > 0.);
            format!(
                "{base};--thumb-opacity:{opacity};{dimension}:{length}px;transform:translate{axis}({offset}px)"
            )
        };
        let has_thumb = Memo::new(move |_| {
            let m = self.metrics.get();
            m.client[i] > 0 && m.max(i) > 0
        });
        let mounted = Memo::new(move |_| self.kind != "hover" || has_thumb.get());
        let state = move || {
            let visible = match self.kind {
                "hover" => self.active[0].get(),
                "scroll" => self.active[i].get(),
                "auto" => has_thumb.get(),
                _ => return None,
            };
            Some(if visible || drag.active.get().is_some() {
                "visible"
            } else {
                "hidden"
            })
        };
        let hover = move |enter| {
            self.hovered.set(enter);
            if self.kind == "scroll" {
                self.show(i, (!enter).then_some(self.delay));
            }
        };
        (move||mounted.get().then(||view!{
            <div node_ref=drag.node class=bar.clone() style=css.clone() data-orientation=orient data-mantine-scrollbar="true"
                data-state=state data-hidden=move||flag(self.kind=="never" || self.present_only && !has_thumb.get())
                data-vertical-scrollbar-position=(!self.position.is_empty()).then_some(self.position)
                on:pointerenter=move|_|hover(true) on:pointerleave=move|_|hover(false)
                on:pointerdown=down on:pointermove=move|e|drag.moved(e,false)
                on:pointerup=move|e|drag.end(e) on:pointercancel=move|e|drag.end(e) on:lostpointercapture=move|e|drag.end(e)
                on:wheel=move|e|{
                    if let Some(v)=self.viewport.get_untracked(){
                        let m=Metrics::read(&v);
                        let delta=if vertical{e.delta_y()}else{e.delta_x()};
                        let next=m.pos[i]+delta;
                        if next>0. && next<f64::from(m.max(i)){e.prevent_default();}
                        if vertical{v.scroll_by_with_x_and_y(0.,delta);}
                        else{v.scroll_by_with_x_and_y(delta,0.);}
                    }
                }>
                {let thumb=thumb.clone();let style=style.clone();
                    move||has_thumb.get().then(||view!{<div class=thumb.clone() style=style.clone() data-state="visible"></div>})}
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
            let enabled=[scrollbars.contains('x'),scrollbars.contains('y')];
            let state=ScrollState{
                viewport,metrics,kind,enabled,position:vertical_scrollbar_position,
                present_only:offset_scrollbars=="present",delay:scroll_hide_delay,
                hovered:RwSignal::new(false),active:Default::default(),tracks:Default::default(),
                timer:std::array::from_fn(|_|StoredValue::new(None)),
            };
            on_cleanup(move||for timer in state.timer {
                if let Some(t)=timer.try_get_value().flatten(){t.clear();}
            });
            if let Some(cb)=on_overflow_change{
                Effect::new(move|prev:Option<bool>|{
                    let m=metrics.get();
                    let overflow=m.max(0)>0||m.max(1)>0;
                    if prev.unwrap_or(false)!=overflow{cb.run(overflow);}
                    overflow
                });
            }
            let reached=StoredValue::new([true,false,true,false]);
            let scroll=move|_|{
                if let Some(el)=viewport.get_untracked(){
                    let old=metrics.get_untracked();
                    let next=Metrics::read(&el);
                    metrics.set(next);
                    if kind=="scroll"{
                        for i in 0..2{
                            if old.pos[i]!=next.pos[i]{state.show(i,Some(scroll_hide_delay+100));}
                        }
                    }
                    if let Some(cb)=on_scroll_position_change{cb.run(next.position());}
                    let previous=reached.get_value();
                    let current=next.reached();
                    reached.set_value(current);
                    for (i,cb) in [on_top_reached,on_bottom_reached,on_left_reached,on_right_reached].into_iter().enumerate(){
                        if let Some(cb)=cb&&current[i]&&!previous[i]{cb.run(());}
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
            let fade=move|axis:char,edge:usize|flag(scroll_fade.contains(axis)&&!metrics.get().fade_edges()[edge]);
            let corner=move|i:usize|{
                if kind=="scroll" || !enabled.iter().all(|&v|v)
                    || kind=="hover" && (metrics.get().max(0)==0 || metrics.get().max(1)==0){
                    0
                }else{state.tracks[i].get().thickness}
            };
            let corner_class=styles.classes("corner",area::CORNER);
            let root=view!{<div class=styles.classes("root",area::ROOT) style=styles.css("root",&vars)
                data-autosize=flag($autosize) style:--sa-corner-width=move||format!("{}px",corner(1)) style:--sa-corner-height=move||format!("{}px",corner(0))
                on:pointerenter=move|_|state.hover(true) on:pointerleave=move|_|state.hover(false)>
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
                {move||(corner(0)>0 && corner(1)>0).then(||view!{
                    <div class=corner_class.clone() data-hovered=move||flag(state.hovered.get())
                        data-vertical-scrollbar-position=(!vertical_scrollbar_position.is_empty()).then_some(vertical_scrollbar_position)
                        style="width:var(--sa-corner-width);height:var(--sa-corner-height)"></div>
                })}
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
                !show_end_control && m.at_end(0)
            } else {
                !show_start_control && m.pos[0] == 0.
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
                metrics.set(m);if let Some(f)=on_scroll_position_change{f.run(m.position().x);}
            }>
            <div node_ref=content class=styles.classes("content",sc::CONTENT) style=styles.css("content","")>{children()}</div>
        </div>
        {control(true,end_label,end_control_icon)}
    </div>}
}
