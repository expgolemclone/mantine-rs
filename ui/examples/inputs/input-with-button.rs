use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn InputWithButton() -> impl IntoView {
    view! {
        <TextInput
            radius="xl"
            size="md"
            placeholder="Search questions"
            aria_label="Search questions"
            styles=Styles::default()
                .style(
                    "wrapper",
                    "--input-right-section-width:42px;--input-right-section-pointer-events:all",
                )
            left_section=move || {
                view! {
                    <Icon
                        icon=tb::TbSearchOutline
                        width="18"
                        height="18"
                        style="stroke-width:1.5;"
                    />
                }
            }
            right_section=move || {
                view! {
                    <ActionIcon size="32" radius="xl" variant="filled" attr:aria-label="Search">
                        <Icon
                            icon=tb::TbArrowRightOutline
                            width="18"
                            height="18"
                            style="stroke-width:1.5;"
                        />
                    </ActionIcon>
                }
            }
        />
    }
}
