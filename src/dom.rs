use leptos::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Element, ResizeObserver};

struct Observation {
    observer: ResizeObserver,
    _handler: Closure<dyn FnMut()>,
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// The owning effect disposes the observer and JS callback on rerun or unmount.
pub(crate) fn observe(elements: &[&Element], measure: impl FnMut() + 'static) {
    let handler = Closure::wrap(Box::new(measure) as Box<dyn FnMut()>);
    let observer = ResizeObserver::new(handler.as_ref().unchecked_ref()).unwrap();
    for el in elements {
        observer.observe(el);
    }
    StoredValue::new_local(Observation {
        observer,
        _handler: handler,
    });
}

pub(crate) fn watch_children(el: &Element, change: impl FnMut() + 'static) {
    let handler = Closure::wrap(Box::new(change) as Box<dyn FnMut()>);
    let observer = web_sys::MutationObserver::new(handler.as_ref().unchecked_ref()).unwrap();
    let config = web_sys::MutationObserverInit::new();
    config.set_child_list(true);
    observer.observe_with_options(el, &config).unwrap();
    struct Watch {
        observer: web_sys::MutationObserver,
        _handler: Closure<dyn FnMut()>,
    }
    impl Drop for Watch {
        fn drop(&mut self) {
            self.observer.disconnect();
        }
    }
    StoredValue::new_local(Watch {
        observer,
        _handler: handler,
    });
}

pub(crate) fn css_px(style: &web_sys::CssStyleDeclaration, name: &str) -> f64 {
    style
        .get_property_value(name)
        .unwrap_or_default()
        .trim_end_matches("px")
        .parse()
        .unwrap_or_default()
}

pub(crate) fn focus(el: &Element) {
    if let Some(el) = el.dyn_ref::<web_sys::HtmlElement>() {
        let _ = el.focus();
    }
}

pub(crate) fn navigate(
    event: &web_sys::KeyboardEvent,
    container: &str,
    item: &str,
    vertical: bool,
    wrap: bool,
    activate: bool,
) {
    if event.alt_key() || event.ctrl_key() || event.meta_key() || event.is_composing() {
        return;
    }
    let Some(elem) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
        return;
    };
    navigate_from(event, &elem, container, item, vertical, wrap, activate);
}

pub(crate) fn navigate_from(
    event: &web_sys::KeyboardEvent,
    elem: &Element,
    container: &str,
    item: &str,
    vertical: bool,
    wrap: bool,
    activate: bool,
) {
    let Ok(Some(root)) = elem.closest(container) else {
        return;
    };
    let Ok(Some(current)) = elem.closest(item) else {
        return;
    };
    let rtl = window()
        .get_computed_style(&root)
        .ok()
        .flatten()
        .is_some_and(|css| css.get_property_value("direction").as_deref() == Ok("rtl"));
    let key = event.key();
    let delta = match key.as_str() {
        "ArrowDown" if vertical => 1,
        "ArrowUp" if vertical => -1,
        "ArrowLeft" if !vertical => {
            if rtl {
                1
            } else {
                -1
            }
        }
        "ArrowRight" if !vertical => {
            if rtl {
                -1
            } else {
                1
            }
        }
        "Home" | "End" => 0,
        _ => return,
    };
    let items = root.query_selector_all(item).unwrap();
    let items = (0..items.length())
        .filter_map(|i| items.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
        .filter(|el| {
            el.closest(container).ok().flatten().as_ref() == Some(&root)
                && !el
                    .matches(":disabled,[aria-disabled=true],[hidden]")
                    .unwrap_or(false)
        })
        .collect::<Vec<_>>();
    let Some(index) = items
        .iter()
        .position(|el| el.as_ref() as &Element == &current)
    else {
        return;
    };
    let len = items.len() as i32;
    let i = match key.as_str() {
        "Home" => 0,
        "End" => len - 1,
        _ if wrap => (index as i32 + delta).rem_euclid(len),
        _ => (index as i32 + delta).clamp(0, len - 1),
    };
    event.prevent_default();
    event.stop_propagation();
    let next = &items[i as usize];
    focus(next);
    if activate && index != i as usize {
        next.click();
    }
}

// Stable web-sys getters round or truncate fractional pointer and scroll coordinates.
pub(crate) fn coordinate(obj: &wasm_bindgen::JsValue, key: &str) -> f64 {
    js_sys::Reflect::get(obj, &key.into())
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or_default()
}

pub(crate) fn pointer_offset(e: &web_sys::PointerEvent, rect: &web_sys::DomRect) -> [f64; 2] {
    [
        coordinate(e, "clientX") - rect.left(),
        coordinate(e, "clientY") - rect.top(),
    ]
}

#[derive(Clone, Copy)]
pub(crate) struct Point {
    pub offset: [f64; 2],
    size: [f64; 2],
    rtl: bool,
    pub start: bool,
}
impl Point {
    pub fn x(self) -> f64 {
        (self.offset[0] / self.size[0]).clamp(0., 1.)
    }
    pub fn y(self) -> f64 {
        (self.offset[1] / self.size[1]).clamp(0., 1.)
    }
    pub fn ratio(self, vertical: bool) -> f64 {
        if vertical {
            1. - self.y()
        } else if self.rtl {
            1. - self.x()
        } else {
            self.x()
        }
    }
    pub fn angle(self) -> f64 {
        let dx = self.offset[0] - self.size[0] / 2.;
        let dy = self.offset[1] - self.size[1] / 2.;
        180. - dx.atan2(dy).to_degrees()
    }
    pub fn focus_on_start(self, target: NodeRef<leptos::html::Div>) {
        if self.start
            && let Some(el) = target.get_untracked()
        {
            let opts = web_sys::FocusOptions::new();
            opts.set_prevent_scroll(true);
            opts.set_focus_visible(false);
            let _ = el.focus_with_options(&opts);
        }
    }
}
pub(crate) fn rtl(el: &Element) -> bool {
    window()
        .get_computed_style(el)
        .ok()
        .flatten()
        .is_some_and(|css| css.get_property_value("direction").as_deref() == Ok("rtl"))
}

#[derive(Clone, Copy)]
pub(crate) struct Drag {
    pub node: NodeRef<leptos::html::Div>,
    pub active: RwSignal<Option<i32>>,
    disabled: Signal<bool>,
    update: Callback<Point>,
    finish: Option<Callback<()>>,
}
impl Drag {
    pub fn new(
        disabled: Signal<bool>,
        update: impl Fn(Point) + Send + Sync + 'static,
        finish: Option<Callback<()>>,
    ) -> Self {
        Self {
            node: NodeRef::new(),
            active: RwSignal::new(None),
            disabled,
            update: Callback::new(update),
            finish,
        }
    }
    pub fn point(self, e: &web_sys::PointerEvent, start: bool) -> Option<Point> {
        let root = self.node.get_untracked()?;
        let rect = root.get_bounding_client_rect();
        let size = [rect.width(), rect.height()];
        if size[0] <= 0. || size[1] <= 0. {
            return None;
        }
        Some(Point {
            offset: pointer_offset(e, &rect),
            size,
            rtl: rtl(&root),
            start,
        })
    }
    pub fn down(self, e: web_sys::PointerEvent) {
        if self.disabled.get_untracked() || e.button() != 0 || !e.is_primary() {
            return;
        }
        if let Some(el) = self.node.get_untracked()
            && let Some(pt) = self.point(&e, true)
        {
            e.prevent_default();
            let _ = el.set_pointer_capture(e.pointer_id());
            self.active.set(Some(e.pointer_id()));
            self.update.run(pt);
        }
    }
    pub fn moved(self, e: web_sys::PointerEvent, hover: bool) {
        if self.disabled.get_untracked() {
            return;
        }
        if (hover || self.active.get_untracked() == Some(e.pointer_id()))
            && let Some(pt) = self.point(&e, false)
        {
            self.update.run(pt);
        }
    }
    pub fn end(self, e: web_sys::PointerEvent) {
        if self.active.get_untracked() == Some(e.pointer_id()) {
            self.active.set(None);
            if let Some(f) = self.finish {
                f.run(());
            }
        }
    }
}
