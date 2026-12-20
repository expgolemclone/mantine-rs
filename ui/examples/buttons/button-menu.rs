use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn ButtonMenu() -> impl IntoView {
    let actions = [
        ("Project", "Ctrl + P", "blue", tb::TbPackageOutline),
        ("Task", "Ctrl + T", "pink", tb::TbSquareCheckOutline),
        ("Team", "Ctrl + U", "cyan", tb::TbUsersOutline),
        ("Event", "Ctrl + E", "violet", tb::TbCalendarOutline),
    ];
    view! {
        <Menu position="top-end" width="220" radius="md">
            <MenuTarget>
                <Button
                    right_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbChevronDownOutline
                                width="18"
                                height="18"
                                style="stroke-width:1.5;"
                            />
                        }
                    }
                    radius="md"
                    styles=Styles::default().style("root", "padding-right:12px")
                >
                    "Create new"
                </Button>
            </MenuTarget>
            <MenuDropdown>
                {actions
                    .into_iter()
                    .map(|(item, key, color, icon)| {
                        view! {
                            <MenuItem
                                left_section=move || {
                                    view! {
                                        <Icon
                                            icon=icon
                                            width="16"
                                            height="16"
                                            style=format!(
                                                "stroke-width:1.5;color:var(--mantine-color-{color}-6)",
                                            )
                                        />
                                    }
                                }
                                right_section=move || {
                                    view! {
                                        <Text
                                            size="xs"
                                            weight="700"
                                            color="dimmed"
                                            styles=Styles::default()
                                                .style("root", "text-transform:uppercase")
                                        >
                                            {key}
                                        </Text>
                                    }
                                }
                            >
                                {item}
                            </MenuItem>
                        }
                    })
                    .collect_view()}
            </MenuDropdown>
        </Menu>
    }
}
