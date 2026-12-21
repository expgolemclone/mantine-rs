use super::{axis::*, controls::*, events::*, model::*};
use crate::{dates::*, dom, theme::*};
use chrono::Duration;
use gloo_events::EventListener;
use leptos::{
    ev,
    prelude::*,
    tachys::{
        html::{attribute::custom::custom_attribute, event::on},
        view::add_attr::AddAnyAttr,
    },
};
use wasm_bindgen::JsCast;
use web_sys::{DragEvent, Element, KeyboardEvent, PointerEvent};

pub fn handle_resources_grid_key_down(event: &KeyboardEvent, columns: usize) {
    if event.default_prevented() || event.is_composing() || event.alt_key() {
        return;
    }
    let Some(item) = event
        .target()
        .and_then(|v| v.dyn_into::<Element>().ok())
        .and_then(|v| v.closest("[data-slot]").ok().flatten())
    else {
        return;
    };
    let Some(container) = item.closest("[data-slot-grid]").ok().flatten() else {
        return;
    };
    let kind = item.get_attribute("data-slot").unwrap_or_default();
    let Ok(all) = container.query_selector_all(&format!("[data-slot='{kind}']")) else {
        return;
    };
    let count = all.length() as i32;
    let Some(at) = (0..count).find(|i| {
        all.item(*i as u32)
            .is_some_and(|el| el.is_same_node(Some(&item)))
    }) else {
        return;
    };
    let cols = columns.max(1) as i32;
    let rtl = dom::rtl(&item);
    let vertical = kind == "week-time";
    let (horizontal_step, vertical_step) = if vertical { (cols, 1) } else { (1, cols) };
    let h = if rtl {
        -horizontal_step
    } else {
        horizontal_step
    };
    let step = match event.key().as_str() {
        "ArrowLeft" => -h,
        "ArrowRight" => h,
        "ArrowDown" => vertical_step,
        "ArrowUp" => -vertical_step,
        "Home" => {
            if event.ctrl_key() {
                -at
            } else {
                -(at % cols)
            }
        }
        "End" => {
            if event.ctrl_key() {
                count - 1 - at
            } else {
                cols - 1 - at % cols
            }
        }
        _ => return,
    };
    event.prevent_default();
    event.stop_propagation();
    if step == 0 {
        return;
    }
    let mut next = at + step;
    while (0..count).contains(&next) {
        let Some(node) = all
            .item(next as u32)
            .and_then(|v| v.dyn_into::<Element>().ok())
        else {
            return;
        };
        if !node
            .matches(":disabled,[data-hidden],[data-day-placeholder]")
            .unwrap_or(true)
        {
            dom::focus(&node);
            return;
        }
        next += step;
    }
}

#[derive(Clone)]
pub(super) struct Booking {
    pub style: String,
    pub size: &'static str,
    pub hanging: &'static str,
    pub nowrap: bool,
    pub resize: bool,
    pub horizontal: bool,
    pub background_class: String,
    pub handle_class: String,
    pub clip_start: bool,
    pub clip_end: bool,
}
impl Default for Booking {
    fn default() -> Self {
        Self {
            style: String::new(),
            size: "",
            hanging: "",
            nowrap: false,
            resize: false,
            horizontal: false,
            background_class: String::new(),
            handle_class: String::new(),
            clip_start: false,
            clip_end: false,
        }
    }
}

impl Model {
    pub fn bind_interaction(self) {
        Effect::new(move |_| {
            if self.range.get().is_some() {
                let end = move || {
                    if let Some((a, b)) = self.range.get_untracked() {
                        self.range.set(None);
                        if a != b {
                            self.suppress_click.set_value(true);
                            if let Some(f) = self.cfg().o.callbacks.on_slot_drag_end {
                                f.run(ScheduleSlot {
                                    start: a.start.min(b.start),
                                    end: a.end.max(b.end),
                                    resource_id: a.resource_id,
                                    all_day: a.all_day,
                                });
                            }
                            request_animation_frame(move || {
                                self.suppress_click.try_set_value(false);
                            });
                        }
                    }
                };
                StoredValue::new_local(EventListener::new(&window(), "pointerup", move |_| end()));
                StoredValue::new_local(EventListener::new(&window(), "pointercancel", move |_| {
                    self.range.set(None)
                }));
            }
        });
        Effect::new(move |_| {
            if self.drag.is_dragging()
                || self.range.with(Option::is_some)
                || self.drag.resizing.with(Option::is_some)
            {
                StoredValue::new_local(EventListener::new(&document(), "keydown", move |e| {
                    if e.unchecked_ref::<KeyboardEvent>().key() == "Escape" {
                        self.range.set(None);
                        self.target.set(None);
                        self.drag.finish();
                    }
                }));
            }
        });
    }
    fn accepted(self, placement: &SchedulePlacement) -> Result<(), Vec<ScheduleEventData>> {
        let c = self.cfg();
        let o = &c.o;
        let candidate = &placement.candidate;
        let custom = match placement.action {
            ScheduleAction::Drop => o.callbacks.can_drop_event,
            ScheduleAction::Resize(_) => o.callbacks.can_resize_event_to,
        };
        if candidate.end <= candidate.start || custom.is_some_and(|f| !f.run(placement.clone())) {
            return Err(Vec::new());
        }
        if o.prevent_event_overlap || o.callbacks.conflicts.is_some() {
            let bounds = [candidate.start.date(), candidate.end_day()];
            let events = self.expand(bounds);
            let conflicts = event_conflicts(candidate, &events, c.resources)
                .into_iter()
                .filter(|other| {
                    o.callbacks
                        .conflicts
                        .is_none_or(|f| f.run(((*other).clone(), candidate.clone())))
                })
                .cloned()
                .collect::<Vec<_>>();
            if !conflicts.is_empty() {
                return Err(conflicts);
            }
        }
        Ok(())
    }
    fn commit(self, placement: SchedulePlacement) {
        let c = self.cfg();
        let cb = &c.o.callbacks;
        match self.accepted(&placement) {
            Err(conflicts) => {
                if let Some(f) = cb.on_event_placement_rejected {
                    f.run(PlacementRejected {
                        placement,
                        conflicts,
                    });
                }
            }
            Ok(()) => {
                if let Some(f) = match placement.action {
                    ScheduleAction::Drop => cb.on_event_drop,
                    ScheduleAction::Resize(_) => cb.on_event_resize,
                } {
                    f.run(placement);
                }
            }
        }
    }
    pub(super) fn resize(
        self,
        item: ScheduleEventData,
        edge: ResizeEdge,
        e: PointerEvent,
        horizontal: bool,
    ) {
        if e.button() != 0 {
            return;
        }
        e.prevent_default();
        e.stop_propagation();
        let Some(element) = e
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .and_then(|el| {
                el.closest("[data-event-id],[data-resize-event]")
                    .ok()
                    .flatten()
            })
        else {
            return;
        };
        let c = self.cfg();
        let o = &c.o;
        let rect = element.get_bounding_client_rect();
        let pixels = if horizontal {
            rect.width()
        } else {
            rect.height()
        };
        if pixels <= 0. {
            return;
        }
        let time_per_pixel = item.duration().num_seconds() as f64 / pixels;
        let axis = c.axis();
        let snap = if c.resources
            && (c.view == super::header::ScheduleViewLevel::Month || c.o.layout == "days")
        {
            86400
        } else {
            clamp_interval_minutes(o.event_resize_interval.unwrap_or(axis.interval_minutes)) as i64
                * 60
        };
        let direction = if horizontal && dom::rtl(&element) {
            -1.
        } else {
            1.
        };
        let point = move |e: &PointerEvent| {
            if horizontal {
                e.client_x()
            } else {
                e.client_y()
            }
        };
        let begin = point(&e);
        let pointer = e.pointer_id();
        self.drag.resizing.set(Some((item.id.clone(), edge)));
        let proposed = move |ev: &PointerEvent| {
            let delta = f64::from(point(ev) - begin) * direction * time_per_pixel;
            let ticks = (delta / snap as f64).round() as i64;
            let mut candidate = item.clone();
            let change = Duration::seconds(ticks * snap);
            match edge {
                ResizeEdge::Start => {
                    candidate.start = (item.start + change).min(item.end - Duration::seconds(snap))
                }
                ResizeEdge::End => {
                    candidate.end = (item.end + change).max(item.start + Duration::seconds(snap))
                }
            }
            SchedulePlacement {
                action: ScheduleAction::Resize(edge),
                event: item.clone(),
                candidate,
            }
        };
        let moved = proposed.clone();
        let listeners = StoredValue::new_local(Vec::<EventListener>::new());
        let base = element.get_attribute("style").unwrap_or_default();
        let el = element.clone();
        let saved = base.clone();
        let clear = move || {
            let _ = el.set_attribute("style", &saved);
            self.drag.resizing.set(None);
            listeners.set_value(Vec::new());
        };
        let cancel = clear.clone();
        let finish = clear.clone();
        listeners.set_value(vec![
            EventListener::new(&window(), "pointermove", move |raw| {
                let e = raw.unchecked_ref::<PointerEvent>();
                if e.pointer_id() != pointer {
                    return;
                }
                let proposal = moved(e);
                let span = proposal.candidate.duration().num_seconds() as f64 / time_per_pixel;
                let size = if horizontal { "width" } else { "height" };
                let offset = if edge == ResizeEdge::Start {
                    pixels - span
                } else {
                    0.
                };
                let axis = if horizontal { "X" } else { "Y" };
                let _ = element.set_attribute(
                    "style",
                    &format!("{base};{size}:{span}px;transform:translate{axis}({offset}px);"),
                );
            }),
            EventListener::new(&window(), "pointerup", move |raw| {
                let e = raw.unchecked_ref::<PointerEvent>();
                if e.pointer_id() != pointer {
                    return;
                }
                let next = proposed(e);
                let active = self.drag.resizing.get_untracked().is_some();
                finish();
                if active && next.event != next.candidate {
                    self.commit(next);
                }
            }),
            EventListener::new(&window(), "pointercancel", move |_| cancel()),
            EventListener::new(&window(), "keydown", move |raw| {
                if raw.unchecked_ref::<KeyboardEvent>().key() == "Escape" {
                    clear();
                }
            }),
        ]);
    }
    pub fn booking(self, item: &ScheduleEventData, b: Booking) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let cb = &o.callbacks;
        let interactive = !c.locked() && (!item.background || o.with_interactive_background_events);
        let draggable = interactive
            && o.with_events_drag_and_drop
            && cb.can_drag_event.is_none_or(|f| f.run(item.clone()));
        let with_resize = interactive
            && o.with_event_resize
            && b.resize
            && cb.can_resize_event.is_none_or(|f| f.run(item.clone()));
        let horizontal = b.horizontal;
        let resize = with_resize.then(|| {
            Callback::new(move |(event, edge, e)| self.resize(event, edge, e, horizontal))
        });
        if item.background {
            let styles = c
                .styles
                .clone()
                .class("backgroundEvent", b.background_class)
                .style("backgroundEvent", b.style)
                .class("backgroundEventResizeHandle", b.handle_class);
            return view!{<ScheduleBackgroundEvent event=item.clone() interactive with_resize horizontal styles
                on_event_click=cb.on_event_click on_resize_start=resize render_event_body=cb.render_event_body/>}.into_any();
        }
        let styles = c.styles.clone().style("event", c.css("event", &b.style));
        let end = Callback::new(move |_| {
            self.target.set(None);
            if let Some(f) = self.cfg().o.callbacks.on_event_drag_end {
                f.run(());
            }
        });
        view!{<ScheduleEvent event=item.clone() selector=c.selector radius=if o.radius.is_empty(){"sm".to_string()}else{o.radius.clone()}
            mode=o.mode size=b.size auto_size=true nowrap=b.nowrap hanging=b.hanging draggable with_resize horizontal styles
            on_event_click=cb.on_event_click on_resize_start=resize render_event_body=cb.render_event_body
            on_event_drag_start=cb.on_event_drag_start on_event_drag_end=Some(end)
            attr:data-clip-start=flag(b.clip_start) attr:data-clip-end=flag(b.clip_end)/>
        }.into_any()
    }
    fn drop(self, e: DragEvent, slot: ScheduleSlot, horizontal: bool) {
        let c = self.cfg();
        let o = &c.o;
        let cb = &o.callbacks;
        e.prevent_default();
        self.target.set(None);
        if let Some(item) = self.drag.dragged.get_untracked() {
            let mut candidate = if slot.all_day {
                calculate_month_drop_date(&item, slot.start.date())
            } else {
                let fraction = e
                    .target()
                    .and_then(|t| t.dyn_into::<Element>().ok())
                    .and_then(|el| el.closest("[data-slot]").ok().flatten())
                    .map_or(0., |el| {
                        let rect = el.get_bounding_client_rect();
                        if horizontal {
                            (f64::from(e.client_x()) - rect.left()) / rect.width().max(1.)
                        } else {
                            (f64::from(e.client_y()) - rect.top()) / rect.height().max(1.)
                        }
                    })
                    .clamp(0., 1.);
                calculate_drop_time(&item, slot.start, fraction, c.axis(), o.event_drag_interval)
            };
            if slot.resource_id.is_some() {
                candidate.resource_id = slot.resource_id;
            }
            self.drag.dragged.set(None);
            self.commit(SchedulePlacement {
                event: item,
                candidate,
                action: ScheduleAction::Drop,
            });
        } else if let Some(data) = e.data_transfer() {
            let allowed = cb
                .can_drop_external_event
                .is_none_or(|f| f.run((data.clone(), slot.clone())));
            if let Some(f) = if allowed {
                cb.on_external_event_drop
            } else {
                cb.on_external_drop_rejected
            } {
                f.run((data, slot));
            }
        }
    }
    pub fn bind_slot(
        self,
        view: AnyView,
        slot: ScheduleSlot,
        kind: &'static str,
        columns: usize,
        disabled: bool,
    ) -> AnyView {
        let c = self.cfg();
        let o = &c.o;
        let view = view.add_any_attr((
            custom_attribute("data-slot", kind),
            custom_attribute("data-slot-start", to_date_time_string(slot.start)),
            custom_attribute("data-resource-id", slot.resource_id.clone()),
        ));
        if c.locked() || disabled {
            return view.into_any();
        }
        let select = o.with_drag_slot_select;
        let drops = o.with_events_drag_and_drop || o.callbacks.on_external_event_drop.is_some();
        let horizontal = c.resources;
        let slot = StoredValue::new(slot);
        let selected = move || {
            flag(self.range.with(|r| {
                r.as_ref().is_some_and(|(a, b)| {
                    slot.with_value(|s| {
                        s.resource_id == a.resource_id
                            && s.all_day == a.all_day
                            && s.start >= a.start.min(b.start)
                            && s.start <= a.start.max(b.start)
                    })
                })
            }))
        };
        let target = move || {
            flag(
                self.target
                    .with(|v| v.as_ref().is_some_and(|t| slot.with_value(|s| s == t))),
            )
        };
        let over = move |e: DragEvent| {
            if !drops {
                return;
            }
            e.prevent_default();
            if let Some(t) = e.data_transfer() {
                t.set_drop_effect("move");
            }
            if self
                .target
                .with_untracked(|v| v.as_ref() != Some(&slot.get_value()))
            {
                self.target.set(Some(slot.get_value()));
            }
            if let Some(el) = e
                .target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|el| el.closest("[data-scrollarea-viewport]").ok().flatten())
            {
                let b = el.get_bounding_client_rect();
                let delta = |point: f64, a: f64, b: f64| {
                    if point - a < 28. {
                        -12
                    } else if b - point < 28. {
                        12
                    } else {
                        0
                    }
                };
                let dx = delta(e.client_x().into(), b.left(), b.right());
                let dy = delta(e.client_y().into(), b.top(), b.bottom());
                if dx != 0 {
                    el.set_scroll_left(el.scroll_left() + dx);
                }
                if dy != 0 {
                    el.set_scroll_top(el.scroll_top() + dy);
                }
            }
        };
        view.add_any_attr((
            custom_attribute("data-drag-selected", selected),
            custom_attribute("data-drop-target", target),
            on(ev::keydown, move |e| {
                handle_resources_grid_key_down(&e, columns)
            }),
            on(ev::dragover, over),
            on(ev::drop, move |e| {
                if drops {
                    self.drop(e, slot.get_value(), horizontal);
                }
            }),
            on(ev::dragleave, move |_| {
                if drops {
                    self.target.set(None);
                }
            }),
            on(ev::pointerdown, move |e: PointerEvent| {
                if select && e.button() == 0 {
                    self.suppress_click.set_value(false);
                    self.range.set(Some((slot.get_value(), slot.get_value())));
                }
            }),
            on(ev::pointerenter, move |_| {
                if select && let Some((a, _)) = self.range.get_untracked() {
                    let next = slot.get_value();
                    if next.resource_id == a.resource_id && next.all_day == a.all_day {
                        self.range.set(Some((a, next)));
                    }
                }
            }),
        ))
        .into_any()
    }
}
