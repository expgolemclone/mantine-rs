use crate::sortable::{DragHandle, Sortable};
use leptos::prelude::*;
use mantine::*;

#[component]
pub fn DndList() -> impl IntoView {
    let list = Sortable::new();
    view! {
        <div>
            <For
                each=move || list.rows.get()
                key=|item| item.2
                children=move |(number, mass, symbol, name)| {
                    view! {
                        <div
                            data-sort-row=""
                            class="dnd-list-item"
                            class:dnd-list-item-dragging=move || list.dragging(symbol)
                            style=move || list.position(symbol)
                        >
                            <DragHandle list=list symbol=symbol class="dnd-list-drag-handle">
                                <Text styles=Styles::default()
                                    .class("root", "dnd-list-symbol")>{symbol}</Text>
                                <div>
                                    <Text>{name}</Text>
                                    <Text
                                        color="light-dark(var(--mantine-color-gray-7), var(--mantine-color-dark-1))"
                                        size="sm"
                                    >
                                        "Position: "
                                        {number}
                                        " • Mass: "
                                        {mass}
                                    </Text>
                                </div>
                            </DragHandle>
                        </div>
                    }
                }
            />
        </div>
    }
}
