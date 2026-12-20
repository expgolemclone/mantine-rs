use crate::sortable::{DragHandle, Sortable};
use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn DndListHandle() -> impl IntoView {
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
                            class="dnd-list-handle-item"
                            class:dnd-list-handle-item-dragging=move || list.dragging(symbol)
                            style=move || list.position(symbol)
                        >
                            <DragHandle list=list symbol=symbol class="dnd-list-handle-drag-handle">
                                <Icon
                                    icon=tb::TbGripVerticalOutline
                                    width="18"
                                    height="18"
                                    style="stroke-width:1.5;"
                                />
                            </DragHandle>
                            <Text styles=Styles::default()
                                .class("root", "dnd-list-handle-symbol")>{symbol}</Text>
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
                        </div>
                    }
                }
            />
        </div>
    }
}
