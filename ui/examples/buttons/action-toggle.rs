use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn ActionToggle() -> impl IntoView {
    view! {
        <Center>
            <ActionIcon
                on:click=move |_| {
                    let root = document().document_element().unwrap();
                    let dark = root.get_attribute("data-mantine-color-scheme").as_deref()
                        == Some("dark");
                    root.set_attribute(
                            "data-mantine-color-scheme",
                            if dark { "light" } else { "dark" },
                        )
                        .unwrap();
                }
                variant="default"
                size="xl"
                radius="md"
                attr:aria-label="Toggle color scheme"
            >
                <span class="action-toggle-light">
                    <Icon icon=tb::TbSunOutline width="22" height="22" style="stroke-width:1.5;" />
                </span>
                <span class="action-toggle-dark">
                    <Icon icon=tb::TbMoonOutline width="22" height="22" style="stroke-width:1.5;" />
                </span>
            </ActionIcon>
        </Center>
    }
}
