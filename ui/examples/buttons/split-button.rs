use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn SplitButton() -> impl IntoView {
    view! {
        <Group wrap="nowrap" gap="0">
            <Button styles=Styles::default().class("root", "split-button-button")>"Send"</Button>
            <Menu position="bottom-end" width="200">
                <MenuTarget>
                    <ActionIcon
                        variant="filled"
                        size="36"
                        styles=Styles::default().class("root", "split-button-menu-control")
                        attr:aria-label="More options"
                    >
                        <Icon
                            icon=tb::TbChevronDownOutline
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    </ActionIcon>
                </MenuTarget>
                <MenuDropdown>
                    <MenuItem left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbCalendarOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;color:var(--mantine-color-blue-5)"
                            />
                        }
                    }>"Schedule for later"</MenuItem>
                    <MenuItem left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbBookmarkOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;color:var(--mantine-color-blue-5)"
                            />
                        }
                    }>"Save draft"</MenuItem>
                    <MenuItem left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbTrashOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;color:var(--mantine-color-blue-5)"
                            />
                        }
                    }>"Delete"</MenuItem>
                </MenuDropdown>
            </Menu>
        </Group>
    }
}
