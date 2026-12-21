use super::{axis::*, controls::*, events::*, model::*};
use crate::{dates::*, dom, theme::*};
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

#[derive(Clone, PartialEq)]
pub(super) enum DropTarget {
    Slot(ScheduleSlot),
    Preview {
        day: CalendarDate,
        resource: Option<String>,
        start: f64,
        span: f64,
        invalid: bool,
    },
}

#[derive(Clone, PartialEq)]
pub(super) struct ResizePreview {
    pub placement: SchedulePlacement,
    pub invalid: bool,
}

#[derive(Clone, Default)]
pub(super) struct Booking {
    pub style: String,
    pub size: &'static str,
    pub hanging: &'static str,
    pub nowrap: bool,
    pub resize: bool,
    pub cascade: bool,
    pub horizontal: bool,
    pub background_class: String,
    pub handle_class: String,
    pub clip_start: bool,
    pub clip_end: bool,
    pub sticky_label_offset: Option<String>,
}

impl Model {
    // Pointer release also generates a click on the resized event or selected slot.
    fn suppress_next_click(self) {
        self.suppress_click.set_value(true);
        request_animation_frame(move || {
            self.suppress_click.try_set_value(false);
        });
    }

    pub fn bind_interaction(self) {
        Effect::new(move |_| {
            if self.range.get().is_some() {
                let end = move || {
                    if let Some((a, b)) = self.range.get_untracked() {
                        self.range.set(None);
                        if a != b {
                            self.suppress_next_click();
                            if let Some(f) = self.cfg().o.callbacks.on_slot_drag_end {
                                f.run(ScheduleSlot {
                                    start: a.start.min(b.start),
                                    end: a.end.max(b.end),
                                    resource_id: a.resource_id,
                                    all_day: a.all_day,
                                });
                            }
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
            if self.drag.is_dragging() || self.range.with(Option::is_some) {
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
        if e.button() != 0 || self.drag.resizing.with_untracked(Option::is_some) {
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
        let Some(grid) = element.parent_element() else {
            return;
        };
        let c = self.cfg();
        let by_day = horizontal && c.by_day();
        let axis = c.axis();
        let snap = c.o.event_resize_interval;
        let days = if horizontal {
            c.resource_days(self.date.get_untracked())
        } else {
            vec![item.start.date()]
        };
        let day_index = days
            .iter()
            .position(|d| *d == item.start.date())
            .unwrap_or_default();
        let pointer = e.pointer_id();
        let base = element.get_attribute("style").unwrap_or_default();
        let restore = element.clone();
        let saved = base.clone();
        self.drag.resizing.set(Some((item.id.clone(), edge)));
        let clear = move || {
            if !by_day {
                let _ = restore.set_attribute("style", &saved);
            }
            self.drag.resizing.set(None);
            self.resize_preview.set(None);
            self.resize_listeners.set_value(Vec::new());
        };
        let cancel = clear.clone();
        let finish = clear.clone();
        self.resize_listeners.set_value(vec![
            EventListener::new(&window(), "pointermove", move |raw| {
                let e = raw.unchecked_ref::<PointerEvent>();
                if e.pointer_id() != pointer {
                    return;
                }
                let bounds = grid.get_bounding_client_rect();
                let x = f64::from(e.client_x());
                let candidate = if by_day {
                    let fraction =
                        get_day_relative_percent(x, bounds.left(), bounds.width(), 0, 1) / 100.;
                    let index = (fraction * days.len() as f64) as usize;
                    calculate_month_resize_dates(&item, edge, days[index.min(days.len() - 1)])
                } else {
                    let fraction = if horizontal {
                        get_day_relative_percent(
                            x,
                            bounds.left(),
                            bounds.width(),
                            day_index,
                            days.len(),
                        ) / 100.
                    } else {
                        (f64::from(e.client_y()) - bounds.top()) / bounds.height().max(1.)
                    };
                    calculate_resize_time(&item, edge, fraction, axis, snap)
                };
                if self.resize_preview.with_untracked(|p| {
                    p.as_ref()
                        .is_some_and(|p| p.placement.candidate == candidate)
                }) {
                    return;
                }
                if !by_day {
                    let (start, span) = get_day_position(&candidate, item.start.date(), axis);
                    let position = if horizontal {
                        let count = days.len() as f64;
                        let left = (day_index as f64 * 100. + start) / count;
                        format!("left:{left}%;width:{}%;right:auto", span / count)
                    } else {
                        format!("top:{start}%;height:{span}%;bottom:auto")
                    };
                    let _ = element.set_attribute("style", &format!("{base};{position}"));
                }
                let placement = SchedulePlacement {
                    action: ScheduleAction::Resize(edge),
                    event: item.clone(),
                    candidate,
                };
                let invalid = self.accepted(&placement).is_err();
                self.resize_preview
                    .set(Some(ResizePreview { placement, invalid }));
            }),
            EventListener::new(&window(), "pointerup", move |raw| {
                if raw.unchecked_ref::<PointerEvent>().pointer_id() != pointer {
                    return;
                }
                let last = self.resize_preview.get_untracked();
                self.suppress_next_click();
                finish();
                if let Some(ResizePreview { placement, .. }) = last
                    && placement.event != placement.candidate
                {
                    self.commit(placement);
                }
            }),
            EventListener::new(&window(), "pointercancel", move |raw| {
                if raw.unchecked_ref::<PointerEvent>().pointer_id() == pointer {
                    cancel();
                }
            }),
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
        let on_event_click = cb.on_event_click.map(|f| {
            Callback::new(move |args| {
                if !self.suppress_click.get_value() {
                    f.run(args);
                }
            })
        });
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
        if item.background && !(c.resources && c.by_day()) {
            let styles = c
                .styles
                .clone()
                .class("backgroundEvent", b.background_class)
                .style("backgroundEvent", b.style)
                .class("backgroundEventResizeHandle", b.handle_class);
            return view!{<ScheduleBackgroundEvent event=item.clone() interactive with_resize horizontal styles
                on_event_click on_resize_start=resize render_event_body=cb.render_event_body/>}.into_any();
        }
        let mut styles = c.styles.clone().style("event", c.css("event", &b.style));
        let mut render_event_body = cb.render_event_body;
        if let Some(offset) = b.sticky_label_offset {
            styles = styles.style("eventInner", c.css("eventInner",
                "display:block;overflow:visible;line-height:var(--resources-week-view-all-day-height)"));
            let render = render_event_body;
            let style = format!(
                "position:sticky;inset-inline-start:calc({offset} + 5px);display:inline-block;max-width:100%;overflow:hidden;text-overflow:ellipsis"
            );
            render_event_body = Some(Callback::new(move |event: ScheduleEventData| {
                let content = match render {
                    Some(f) => f.run(event),
                    None => event.title.into_any(),
                };
                view! {<span style=style.clone()>{content}</span>}.into_any()
            }));
        }
        let end = Callback::new(move |_| {
            self.target.set(None);
            if let Some(f) = self.cfg().o.callbacks.on_event_drag_end {
                f.run(());
            }
        });
        let selector = if c.selector == "DayView" {
            c.selector
        } else {
            "ScheduleEvent"
        };
        let key = item.id.clone();
        let invalid = move || {
            flag(self.resize_preview.with(|p| {
                p.as_ref()
                    .is_some_and(|p| p.invalid && p.placement.event.id == key)
            }))
        };
        view!{<ScheduleEvent event=item.clone() selector radius=if o.radius.is_empty(){"sm".to_string()}else{o.radius.clone()}
            mode=o.mode size=b.size auto_size=true nowrap=b.nowrap hanging=b.hanging draggable with_resize horizontal styles
            on_event_click on_resize_start=resize render_event_body
            on_event_drag_start=cb.on_event_drag_start on_event_drag_end=Some(end)
            attr:data-invalid=invalid attr:data-cascade=flag(b.cascade) attr:data-clip-start=flag(b.clip_start) attr:data-clip-end=flag(b.clip_end)/>
        }.into_any()
    }
    fn drop_proposal(
        self,
        item: ScheduleEventData,
        slot: &ScheduleSlot,
        e: &DragEvent,
    ) -> SchedulePlacement {
        let c = self.cfg();
        let mut candidate = if slot.all_day {
            calculate_month_drop_date(&item, slot.start.date())
        } else {
            let fraction =
                c.o.event_drag_interval
                    .and_then(|_| {
                        e.target()?
                            .dyn_into::<Element>()
                            .ok()?
                            .closest("[data-slot]")
                            .ok()?
                    })
                    .map_or(0., |el| {
                        let rect = el.get_bounding_client_rect();
                        if c.resources {
                            (f64::from(e.client_x()) - rect.left()) / rect.width().max(1.)
                        } else {
                            (f64::from(e.client_y()) - rect.top()) / rect.height().max(1.)
                        }
                    })
                    .clamp(0., 1.);
            calculate_drop_time(
                &item,
                slot.start,
                fraction,
                c.axis(),
                c.o.event_drag_interval,
            )
        };
        if slot.resource_id.is_some() {
            candidate.resource_id.clone_from(&slot.resource_id);
        }
        SchedulePlacement {
            event: item,
            candidate,
            action: ScheduleAction::Drop,
        }
    }

    fn drag_target(self, slot: ScheduleSlot, e: &DragEvent) -> DropTarget {
        let c = self.cfg();
        if !slot.all_day
            && c.o.event_drag_interval.is_some()
            && let Some(item) = self.drag.dragged.get_untracked()
        {
            let placement = self.drop_proposal(item, &slot, e);
            let day = slot.start.date();
            let (start, span) = get_day_position(&placement.candidate, day, c.axis());
            DropTarget::Preview {
                day,
                resource: slot.resource_id,
                start,
                span,
                invalid: self.accepted(&placement).is_err(),
            }
        } else {
            DropTarget::Slot(slot)
        }
    }

    pub fn drag_preview(
        self,
        days: &[CalendarDate],
        resource: Option<&str>,
        part: &str,
        class: String,
    ) -> AnyView {
        let c = self.cfg();
        if c.locked() || !c.o.with_events_drag_and_drop || c.o.event_drag_interval.is_none() {
            return ().into_any();
        }
        let days = days.to_vec();
        let resource = resource.map(str::to_owned);
        let part = part.to_owned();
        (move || {
            let DropTarget::Preview { day, resource: row, start, span, invalid } = self.target.get()? else {
                return None;
            };
            if resource != row {
                return None;
            }
            let index = days.iter().position(|&d| d == day)?;
            let position = if c.resources {
                let count = days.len() as f64;
                let axis = get_time_axis_event_style((index as f64 * 100. + start) / count, span / count, false, 1.);
                format!("position:absolute;inset-block:0;{axis}")
            } else {
                format!("position:absolute;inset-inline:0;top:{start}%;height:{span}%;")
            };
            Some(view! {<div class=class.clone() data-invalid=flag(invalid) style=c.css(&part,&position)></div>})
        }).into_any()
    }

    fn drop(self, e: DragEvent, slot: ScheduleSlot) {
        let c = self.cfg();
        let cb = &c.o.callbacks;
        e.prevent_default();
        self.target.set(None);
        if let Some(item) = self.drag.dragged.get_untracked() {
            let placement = self.drop_proposal(item, &slot, &e);
            self.drag.dragged.set(None);
            self.commit(placement);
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
        let target =
            move || {
                flag(self.target.with(
                    |v| matches!(v, Some(DropTarget::Slot(t)) if slot.with_value(|s| s == t)),
                ))
            };
        let over = move |e: DragEvent| {
            if !drops {
                return;
            }
            e.prevent_default();
            if let Some(t) = e.data_transfer() {
                t.set_drop_effect(if self.drag.dragged.with_untracked(Option::is_some) {
                    "move"
                } else {
                    "copy"
                });
            }
            let target = self.drag_target(slot.get_value(), &e);
            if self.target.with_untracked(|v| v.as_ref() != Some(&target)) {
                self.target.set(Some(target));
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
                    self.drop(e, slot.get_value());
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
