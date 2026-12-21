use super::{axis::*, events::*};
use crate::{
    Modal, classes as c,
    dates::*,
    floating::{FLOAT_CSS, Floating},
    theme::*,
};
use leptos::prelude::*;
use std::{collections::BTreeMap, time::Duration};

pub const DEFAULT_SCHEDULE_LABELS: &[(&str, &str)] = &[
    ("today", "Today"),
    ("next", "Next"),
    ("previous", "Previous"),
    ("more", "More"),
    ("day", "Day"),
    ("week", "Week"),
    ("month", "Month"),
    ("year", "Year"),
    ("allDay", "All day"),
    ("weekday", "Weekday"),
    ("timeSlot", "Time slot"),
    ("selectMonth", "Select month"),
    ("selectYear", "Select year"),
    ("switchToDayView", "Switch to day view"),
    ("switchToWeekView", "Switch to week view"),
    ("switchToMonthView", "Switch to month view"),
    ("switchToYearView", "Switch to year view"),
    ("viewSelectLabel", "Calendar view"),
    ("noEvents", "No events"),
    ("resource", "Resource"),
    ("resources", "Resources"),
    ("resourceSlot", "Resource time slot"),
    ("agenda", "Agenda"),
    ("moreLabel", "+{count} more"),
];
pub type ScheduleLabels = BTreeMap<String, String>;
pub fn get_label(key: &str, labels: &ScheduleLabels) -> String {
    labels
        .get(key)
        .cloned()
        .or_else(|| {
            DEFAULT_SCHEDULE_LABELS
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.to_string())
        })
        .unwrap_or_else(|| key.into())
}
pub(super) fn class(base: &str, selector: &str, part: &str) -> String {
    let hash = base
        .split_whitespace()
        .find(|s| s.starts_with("m_"))
        .unwrap_or_default();
    join(&[hash, &format!("mantine-{selector}-{part}")])
}
pub(super) fn button(base: &str) -> String {
    join(&["mantine-focus-auto", base, c::unstyled_button::ROOT])
}
pub type RenderEventBody = Callback<ScheduleEventData, AnyView>;
pub type ScheduleEventClick = Callback<(ScheduleEventData, web_sys::MouseEvent)>;
pub type ResizeStart = Callback<(ScheduleEventData, ResizeEdge, web_sys::PointerEvent)>;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResizeEdge {
    Start,
    End,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DragContext {
    pub dragged: RwSignal<Option<ScheduleEventData>>,
    pub resizing: RwSignal<Option<(String, ResizeEdge)>>,
}
impl DragContext {
    pub fn finish(self) {
        self.dragged.set(None);
        self.resizing.set(None);
    }
    pub fn is_dragging(self) -> bool {
        self.dragged.with(Option::is_some)
    }
    pub(super) fn resizing_edge(self, id: &str) -> Option<ResizeEdge> {
        self.resizing.with(|state| {
            state
                .as_ref()
                .filter(|(key, _)| key == id)
                .map(|(_, edge)| *edge)
        })
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct EventActions {
    pub click: Option<ScheduleEventClick>,
    pub render: Option<RenderEventBody>,
    pub drag_start: Option<Callback<ScheduleEventData>>,
    pub drag_end: Option<Callback<()>>,
    pub resize: Option<ResizeStart>,
    pub context: Option<DragContext>,
}
impl EventActions {
    fn content(self, event: &ScheduleEventData) -> AnyView {
        if let Some(render) = self.render {
            render.run(event.clone())
        } else {
            event.title.clone().into_any()
        }
    }
    fn resizing_edge(self, event: StoredValue<ScheduleEventData>) -> Option<ResizeEdge> {
        let ctx = self.context?;
        event.with_value(|e| ctx.resizing_edge(&e.id))
    }

    pub(super) fn handles(
        self,
        event: StoredValue<ScheduleEventData>,
        class: String,
        horizontal: bool,
        [start, end]: [bool; 2],
    ) -> [Option<AnyView>; 2] {
        [(ResizeEdge::Start, start), (ResizeEdge::End, end)].map(|(edge, visible)| {
            if !visible {
                return None;
            }
            let side = match (horizontal, edge) {
                (false, ResizeEdge::Start) => "top",
                (false, ResizeEdge::End) => "bottom",
                (true, ResizeEdge::Start) => "start",
                (true, ResizeEdge::End) => "end",
            };
            let active = move || flag(horizontal && self.resizing_edge(event) == Some(edge));
            Some(view! {
                <div class=class.clone() data-edge=side data-active=active
                    on:pointerdown=move|e|if let Some(f)=self.resize{f.run((event.get_value(),edge,e));}/>
            }.into_any())
        })
    }
}
#[component]
pub fn ScheduleEvent(
    event: ScheduleEventData,
    #[prop(default = "ScheduleEvent")] selector: &'static str,
    #[prop(optional, into)] size: String,
    #[prop(optional, into)] variant: String,
    #[prop(default="sm".into(),into)] radius: String,
    #[prop(optional)] nowrap: bool,
    #[prop(optional)] auto_size: bool,
    #[prop(optional, into)] hanging: String,
    #[prop(optional)] draggable: bool,
    #[prop(optional)] with_resize: bool,
    #[prop(optional)] horizontal: bool,
    #[prop(optional, into)] is_dragging: Signal<bool>,
    #[prop(optional, into)] is_resizing: Signal<bool>,
    #[prop(default = "default")] mode: &'static str,
    #[prop(optional_no_strip)] on_event_click: Option<ScheduleEventClick>,
    #[prop(optional_no_strip)] on_event_drag_start: Option<Callback<ScheduleEventData>>,
    #[prop(optional_no_strip)] on_event_drag_end: Option<Callback<()>>,
    #[prop(optional_no_strip)] on_resize_start: Option<ResizeStart>,
    #[prop(optional_no_strip)] render_event_body: Option<RenderEventBody>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    use c::schedule_event as css;
    let styles = styles.resolve(selector);
    let locked = mode == "static";
    let draggable = draggable && !locked;
    let resize = with_resize && !locked;
    let ctx = use_context::<DragContext>();
    let actions = EventActions {
        click: on_event_click,
        render: render_event_body,
        drag_start: on_event_drag_start,
        drag_end: on_event_drag_end,
        resize: on_resize_start,
        context: ctx,
    };
    let colors = use_theme().variant(
        &event.color,
        if variant.is_empty() {
            &event.variant
        } else {
            &variant
        },
        Some(true),
    );
    let mut vars = colors.css("event");
    set(&mut vars, "--event-radius", &crate::radius(&radius));
    let title = event.title.clone();
    let key = event.id.clone();
    let body = actions.content(&event);
    let event = StoredValue::new(event);
    let [start, end] = if resize {
        actions.handles(
            event,
            styles.classes(
                "eventResizeHandle",
                &class(css::EVENT_RESIZE_HANDLE, selector, "eventResizeHandle"),
            ),
            horizontal,
            [true; 2],
        )
    } else {
        [None, None]
    };
    let dragging = move || {
        is_dragging.get()
            || ctx.is_some_and(|c| {
                c.dragged.with(|v| {
                    v.as_ref()
                        .is_some_and(|e| event.with_value(|x| x.id == e.id))
                })
            })
    };
    let resizing = move || is_resizing.get() || actions.resizing_edge(event).is_some();
    let drag_start = move |e: web_sys::DragEvent| {
        if !draggable {
            e.prevent_default();
            return;
        }
        let item = event.get_value();
        if let Some(transfer) = e.data_transfer() {
            transfer.set_effect_allowed("move");
            let _ = transfer.set_data(
                "application/json",
                &serde_json::json!({"eventId":item.id}).to_string(),
            );
        }
        if let Some(f) = actions.drag_start {
            f.run(item.clone());
        }
        if let Some(c) = ctx {
            c.dragged.set(Some(item));
        }
    };
    view! {<button type="button" class=styles.classes("event",&button(&class(css::EVENT,selector,"event"))) style=styles.css("event",&vars)
        data-event-id=key title=title data-size=opt(size.clone()) data-auto-size=flag(auto_size) data-hanging=opt(hanging.clone())
        data-draggable=flag(draggable) draggable=draggable.to_string() data-static=flag(locked) tabindex=if locked{-1}else{0}
        data-resizable=flag(resize) data-resizing=move||flag(resizing()) data-dragging=move||flag(dragging())
        data-any-dragging=move||flag(ctx.is_some_and(DragContext::is_dragging))
        on:click=move|e|if !locked&&let Some(f)=actions.click{f.run((event.get_value(),e));}
        on:dragstart=drag_start on:dragend=move|_|{
            if let Some(c)=ctx{c.dragged.set(None);}
            if let Some(f)=actions.drag_end{f.run(());}
        }>
        {start}<div class=styles.classes("eventInner",&class(css::EVENT_INNER,selector,"eventInner")) style=styles.css("eventInner","")
            data-nowrap=flag(nowrap) data-size=opt(size.clone()) data-auto-size=flag(auto_size) data-hanging=opt(hanging.clone())>{body}</div>{end}
    </button>}
}

#[component]
pub fn ScheduleBackgroundEvent(
    event: ScheduleEventData,
    #[prop(optional)] interactive: bool,
    #[prop(optional)] with_resize: bool,
    #[prop(optional)] horizontal: bool,
    #[prop(optional_no_strip)] on_event_click: Option<ScheduleEventClick>,
    #[prop(optional_no_strip)] on_resize_start: Option<ResizeStart>,
    #[prop(optional_no_strip)] render_event_body: Option<RenderEventBody>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let ctx = use_context::<DragContext>();
    let actions = EventActions {
        click: on_event_click,
        render: render_event_body,
        resize: on_resize_start,
        context: ctx,
        ..Default::default()
    };
    let styles = styles.resolve("ScheduleBackgroundEvent");
    let css = use_theme()
        .variant(&event.color, "light", Some(true))
        .css("bg-event");
    let style = styles.css("backgroundEvent", &css);
    let body = actions.content(&event);
    let key = event.id.clone();
    let title = event.title.clone();
    let event = StoredValue::new(event);
    let handles = with_resize.then(|| {
        actions.handles(
            event,
            styles.classes("backgroundEventResizeHandle", ""),
            horizontal,
            [true; 2],
        )
    });
    let resizing = move || flag(actions.resizing_edge(event).is_some());
    if interactive {
        view!{<button type="button" data-event-id=key title=title class=styles.classes("backgroundEvent",&button(""))
            style=style style:pointer-events=move||ctx.is_some_and(DragContext::is_dragging).then_some("none")
            data-interactive="true" data-resizable=flag(with_resize) data-resizing=resizing
            on:click=move|e|if let Some(f)=on_event_click{f.run((event.get_value(),e));}>{handles}{body}</button>}.into_any()
    } else {
        view!{<div class=styles.classes("backgroundEvent","") style=style data-resizable=flag(with_resize) data-resizing=resizing>{handles}{body}</div>}.into_any()
    }
}

pub(super) fn time_bubble_width(label: &str) -> &'static str {
    if label.contains(['m', 'M']) {
        "64px"
    } else {
        "46px"
    }
}

#[component]
pub fn CurrentTimeIndicator(
    #[prop(default = "CurrentTimeIndicator")] selector: &'static str,
    #[prop(optional, into)] start_offset: String,
    #[prop(optional, into)] end_offset: String,
    #[prop(default="0rem".into(),into)] top_offset: String,
    #[prop(optional, into)] time_bubble_start_offset: String,
    #[prop(optional, into)] color: String,
    #[prop(default = true)] with_time_bubble: bool,
    #[prop(default = true)] with_thumb: bool,
    #[prop(default="HH:mm".into(),into)] current_time_format: String,
    #[prop(optional, into)] locale: String,
    #[prop(optional_no_strip)] get_current_time: Option<Callback<(), CalendarDateTime>>,
    #[prop(optional)] axis: Option<ScheduleTimeAxis>,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    use c::current_time_indicator as css;
    let now = move || get_current_time.map_or_else(local_now, |f| f.run(()));
    let stamp = RwSignal::new(now());
    if let Ok(timer) = set_interval_with_handle(move || stamp.set(now()), Duration::from_secs(60)) {
        on_cleanup(move || timer.clear());
    }
    let locale = opt(locale).unwrap_or_else(|| use_dates_context().locale.clone());
    let styles = styles.resolve(selector);
    move || {
        let current = stamp.get();
        let range = axis.unwrap_or_default();
        let label = format_date_time(current, &current_time_format, &locale);
        let mut vars = String::new();
        set(
            &mut vars,
            "--top-offset",
            &format!(
                "calc({}% + {top_offset})",
                get_current_time_position(current.time(), axis)
            ),
        );
        set(&mut vars, "--start-offset", &start_offset);
        set(&mut vars, "--end-offset", &end_offset);
        set(
            &mut vars,
            "--time-bubble-start-offset",
            &time_bubble_start_offset,
        );
        set(&mut vars, "--time-bubble-width", time_bubble_width(&label));
        if !color.is_empty() {
            set(&mut vars, "--indicator-color", &crate::color(&color));
        }
        let part = |key, base| styles.classes(key, &class(base, selector, key));
        is_in_time_range(current.time(),range.start,range.end).then(||view!{
            <div class=part("currentTimeIndicator",css::CURRENT_TIME_INDICATOR) style=styles.css("currentTimeIndicator",&vars)>
                {with_time_bubble.then(||view!{<div class=part("currentTimeIndicatorTimeBubble",css::CURRENT_TIME_INDICATOR_TIME_BUBBLE)>{label}</div>})}
                {with_thumb.then(||view!{<div class=part("currentTimeIndicatorThumb",css::CURRENT_TIME_INDICATOR_THUMB)></div>})}
                <div class=part("currentTimeIndicatorLine",css::CURRENT_TIME_INDICATOR_LINE)></div>
            </div>
        })
    }
}

#[component]
pub fn MoreEvents(
    #[prop(into)] events: Signal<Vec<ScheduleEventData>>,
    #[prop(optional, into)] more_events_count: Option<Signal<usize>>,
    #[prop(optional, into)] radius: String,
    #[prop(default = "popover")] dropdown_type: &'static str,
    #[prop(default = "default")] mode: &'static str,
    #[prop(optional, into)] modal_title: String,
    #[prop(optional)] on_dropdown_close: Option<Callback<()>>,
    #[prop(optional_no_strip)] on_event_click: Option<ScheduleEventClick>,
    #[prop(optional_no_strip)] render_event_body: Option<RenderEventBody>,
    #[prop(optional)] labels: ScheduleLabels,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    use c::more_events as css;
    let styles = styles.resolve("MoreEvents");
    let id = id("more-events");
    let open = RwSignal::new(false);
    let close = Callback::new(move |_| {
        open.set(false);
        if let Some(f) = on_dropdown_close {
            f.run(());
        }
    });
    let label = get_label("moreLabel", &labels);
    let list_class = styles.classes("moreEventsList", css::MORE_EVENTS_LIST);
    let list = move || {
        let items=events.get().into_iter().map(|event|view!{<ScheduleEvent event radius=radius.clone() size="md" mode on_event_click render_event_body/>}).collect_view();
        view! {<div class=list_class.clone()>{items}</div>}.into_any()
    };
    let panel = if dropdown_type == "modal" {
        (move || {
            open.get().then(||{
            let content=list();
            view!{<Modal opened=open title=modal_title.clone() on_close=close>{content}</Modal>}
        })
        })
        .into_any()
    } else {
        let mut config = Floating::at(id.clone(), "bottom-start");
        config.offset = -46.;
        config.width = "260".into();
        config.trap_focus = true;
        config.return_focus = true;
        let node = NodeRef::new();
        config.attach(node, open.into(), close);
        let class = styles.classes(
            "moreEventsDropdown",
            &join(&[c::popover::DROPDOWN, css::MORE_EVENTS_DROPDOWN]),
        );
        let style = styles.css("moreEventsDropdown", FLOAT_CSS);
        (move||open.get().then(||view!{<div class=class.clone() style=style.clone() node_ref=node popover="manual" role="dialog">{list()}</div>})).into_any()
    };
    view! {<button type="button" id=id class=styles.classes("moreEventsButton",&button(css::MORE_EVENTS_BUTTON))
        style=styles.css("moreEventsButton","") data-static=flag(mode=="static") aria-haspopup="dialog" aria-expanded=move||open.get().to_string()
        on:click=move|_|if open.get_untracked(){close.run(());}else{open.set(true);}>
        {move||label.replace("{count}",&more_events_count.map_or_else(||events.with(Vec::len),|n|n.get()).to_string())}
    </button>{panel}}
}
