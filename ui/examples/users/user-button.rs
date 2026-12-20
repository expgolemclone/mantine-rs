use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn UserButton() -> impl IntoView {
    view! {
        <UnstyledButton styles=Styles::default().class("root", "user-button-user")>
            <Group wrap="nowrap">
                <Avatar src="assets/avatar-8.png" radius="xl" alt="Harriette Spoonlicker" />
                <div style="flex:1">
                    <Text size="sm" weight="500">
                        "Harriette Spoonlicker"
                    </Text>
                    <Text color="dimmed" size="xs">
                        "hspoonlicker@outlook.com"
                    </Text>
                </div>
                <Icon
                    icon=tb::TbChevronRightOutline
                    width="14"
                    height="14"
                    style="stroke-width:1.5;"
                />
            </Group>
        </UnstyledButton>
    }
}
