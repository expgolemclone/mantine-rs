use crate::sortable::{DragHandle, Sortable};
use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn DndTable() -> impl IntoView {
    let list = Sortable::new();
    view! {
        <TableScrollContainer min_width="420">
            <Table styles=Styles::default().class("tr", "dnd-table-item")>
                <TableThead>
                    <TableTr>
                        <TableTh attr:style="width:40px;position:relative">
                            <VisuallyHidden>"Drag handle"</VisuallyHidden>
                        </TableTh>
                        <TableTh attr:style="width:80px">"Position"</TableTh>
                        <TableTh attr:style="width:120px">"Name"</TableTh>
                        <TableTh attr:style="width:80px">"Symbol"</TableTh>
                        <TableTh>"Mass"</TableTh>
                    </TableTr>
                </TableThead>
                <TableTbody>
                    <For
                        each=move || list.rows.get()
                        key=|item| item.2
                        children=move |(number, mass, symbol, name)| {
                            view! {
                                <TableTr
                                    attr:data-sort-row=""
                                    attr:style=move || list.position(symbol)
                                >
                                    <TableTd>
                                        <DragHandle
                                            list=list
                                            symbol=symbol
                                            class="dnd-table-drag-handle"
                                        >
                                            <Icon
                                                icon=tb::TbGripVerticalOutline
                                                width="18"
                                                height="18"
                                                style="stroke-width:1.5;"
                                            />
                                        </DragHandle>
                                    </TableTd>
                                    <TableTd>{number}</TableTd>
                                    <TableTd>{name}</TableTd>
                                    <TableTd>{symbol}</TableTd>
                                    <TableTd>{mass}</TableTd>
                                </TableTr>
                            }
                        }
                    />
                </TableTbody>
            </Table>
        </TableScrollContainer>
    }
}
