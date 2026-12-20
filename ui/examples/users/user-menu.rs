use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn UserMenu() -> impl IntoView {
    view! {
        <Center>
            <Menu with_arrow=true width="300" position="bottom">
                <MenuTarget>
                    <ActionIcon variant="default" attr:aria-label="User settings">
                        <Icon
                            icon=tb::TbDotsOutline
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    </ActionIcon>
                </MenuTarget>
                <MenuDropdown>
                    <MenuItem right_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbChevronRightOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;"
                            />
                        }
                    }>
                        <Group>
                            <Avatar radius="xl" src="assets/avatar-7.png" alt="Nancy Eggshacker" />
                            <div>
                                <Text weight="500">"Nancy Eggshacker"</Text>
                                <Text size="xs" color="dimmed">
                                    "neggshaker@mantine.dev"
                                </Text>
                            </div>
                        </Group>
                    </MenuItem>
                    <MenuDivider />
                    <MenuItem left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbHeartOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;color:var(--mantine-color-red-6)"
                            />
                        }
                    }>"Liked posts"</MenuItem>
                    <MenuItem left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbStarOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;color:var(--mantine-color-yellow-6)"
                            />
                        }
                    }>"Saved posts"</MenuItem>
                    <MenuItem left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbMessageOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;color:var(--mantine-color-blue-6)"
                            />
                        }
                    }>"Your comments"</MenuItem>
                    <MenuLabel>"Settings"</MenuLabel>
                    <MenuItem left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbSettingsOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;"
                            />
                        }
                    }>"Account settings"</MenuItem>
                    <MenuItem left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbSwitchHorizontalOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;"
                            />
                        }
                    }>"Change account"</MenuItem>
                    <MenuItem left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbLogoutOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;"
                            />
                        }
                    }>"Logout"</MenuItem>
                    <MenuDivider />
                    <MenuLabel>"Danger zone"</MenuLabel>
                    <MenuItem left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbPlayerPauseOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;"
                            />
                        }
                    }>"Pause subscription"</MenuItem>
                    <MenuItem
                        color="red"
                        left_section=move || {
                            view! {
                                <Icon
                                    icon=tb::TbTrashOutline
                                    width="16"
                                    height="16"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                    >
                        "Delete account"
                    </MenuItem>
                </MenuDropdown>
            </Menu>
        </Center>
    }
}
