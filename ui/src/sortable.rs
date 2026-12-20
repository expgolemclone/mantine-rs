use leptos::{html, prelude::*};

pub type Element = (u32, f64, &'static str, &'static str);

#[derive(Clone, Copy)]
struct Drag {
    symbol: &'static str,
    start: i32,
    step: f64,
    offset: i32,
}

#[derive(Clone, Copy)]
pub struct Sortable {
    pub rows: RwSignal<Vec<Element>>,
    drag: RwSignal<Option<Drag>>,
}

impl Sortable {
    pub fn new() -> Self {
        let rows = vec![
            (6, 12.011, "C", "Carbon"),
            (7, 14.007, "N", "Nitrogen"),
            (39, 88.906, "Y", "Yttrium"),
            (56, 137.33, "Ba", "Barium"),
            (58, 140.12, "Ce", "Cerium"),
        ];
        Self {
            rows: RwSignal::new(rows),
            drag: RwSignal::new(None),
        }
    }

    fn indices(self, drag: Drag) -> (usize, usize) {
        self.rows.with_untracked(|rows| {
            let from = rows.iter().position(|row| row.2 == drag.symbol).unwrap();
            let delta = (f64::from(drag.offset) / drag.step).round() as isize;
            (from, from.saturating_add_signed(delta).min(rows.len() - 1))
        })
    }

    pub fn dragging(self, symbol: &str) -> bool {
        self.drag.get().is_some_and(|drag| drag.symbol == symbol)
    }

    pub fn position(self, symbol: &str) -> String {
        let Some(drag) = self.drag.get() else {
            return String::new();
        };
        if drag.symbol == symbol {
            return format!("position:relative;z-index:2;translate:0 {}px", drag.offset);
        }
        let (from, to) = self.indices(drag);
        let index = self
            .rows
            .with_untracked(|rows| rows.iter().position(|r| r.2 == symbol).unwrap());
        let y = if from < index && index <= to {
            -drag.step
        } else if to <= index && index < from {
            drag.step
        } else {
            0.0
        };
        format!("translate:0 {y}px;transition:translate 120ms ease")
    }

    fn finish(self) {
        if let Some(drag) = self.drag.get_untracked() {
            let (from, to) = self.indices(drag);
            self.drag.set(None);
            if from != to {
                self.rows.update(|rows| {
                    let row = rows.remove(from);
                    rows.insert(to, row);
                });
            }
        }
    }
}

#[component]
pub fn DragHandle(
    list: Sortable,
    symbol: &'static str,
    class: &'static str,
    children: Children,
) -> impl IntoView {
    let handle = NodeRef::<html::Button>::new();
    let begin = move |start| {
        let button = handle.get_untracked().unwrap();
        let row = button.closest("[data-sort-row]").unwrap().unwrap();
        let rect = row.get_bounding_client_rect();
        let sibling = row
            .next_element_sibling()
            .or_else(|| row.previous_element_sibling())
            .unwrap();
        let step = (rect.top() - sibling.get_bounding_client_rect().top()).abs();
        list.drag.set(Some(Drag {
            symbol,
            start,
            step,
            offset: 0,
        }));
    };
    view! {
        <button
            node_ref=handle
            type="button"
            class=class
            style="touch-action:none;user-select:none;cursor:grab;font:inherit;text-align:inherit"
            aria-label=format!(
                "Move {symbol}. Press Space, use arrow keys, then press Space to drop.",
            )
            aria-pressed=move || list.dragging(symbol).to_string()
            on:pointerdown=move |event| {
                if event.button() != 0 || !event.is_primary() {
                    return;
                }
                handle.get_untracked().unwrap().set_pointer_capture(event.pointer_id()).unwrap();
                begin(event.client_y());
            }
            on:pointermove=move |event| {
                if !event.is_primary() || event.buttons() == 0 {
                    return;
                }
                if let Some(mut drag) = list.drag.get_untracked().filter(|d| d.symbol == symbol) {
                    drag.offset = event.client_y() - drag.start;
                    list.drag.set(Some(drag));
                }
            }
            on:pointerup=move |event| {
                if event.is_primary() {
                    list.finish();
                }
            }
            on:pointercancel=move |_| list.drag.set(None)
            on:keydown=move |event| {
                match event.key().as_str() {
                    " " | "Enter" => {
                        if list.dragging(symbol) {
                            list.finish();
                        } else {
                            begin(0);
                        }
                    }
                    "ArrowUp" | "ArrowDown" if list.dragging(symbol) => {
                        let mut drag = list.drag.get_untracked().unwrap();
                        let (from, to) = list.indices(drag);
                        let direction = if event.key() == "ArrowUp" { -1 } else { 1 };
                        let index = (to as i32 + direction)
                            .clamp(0, list.rows.with_untracked(|rows| rows.len()) as i32 - 1);
                        drag.offset = ((index - from as i32) as f64 * drag.step).round() as i32;
                        list.drag.set(Some(drag));
                    }
                    "Escape" | "Tab" => {
                        list.drag.set(None);
                        return;
                    }
                    _ => return,
                }
                event.prevent_default();
            }
        >
            {children()}
        </button>
    }
}
