use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn HeaderTabs() -> impl IntoView {
    let opened = RwSignal::new(false);
    let menu = RwSignal::new(false);
    let tabs = [
        "Home",
        "Orders",
        "Education",
        "Community",
        "Forums",
        "Support",
        "Account",
        "Helpdesk",
    ];
    let active = RwSignal::new(tabs[0].to_owned());
    view! {
        <header class="header-tabs-header">
            <Container styles=Styles::default().class("root", "header-tabs-main-section") size="md">
                <Group justify="space-between">
                    <span style="display:inline-flex;align-items:center;gap:7px;font-size:21px;font-weight:650;letter-spacing:-0.7px">
                        <img alt="" width="28" height="28" src="assets/mantine.svg" />
                        "Mantine"
                    </span>
                    <Burger
                        opened=opened
                        on:click=move |_| opened.update(|v| *v = !*v)
                        size="sm"
                        styles=Styles::default().class("root", "header-tabs-burger")
                        attr:aria-label="Toggle navigation"
                        attr:aria-expanded=move || opened.get().to_string()
                    />
                    <Menu width="260" opened=menu position="bottom-end">
                        <MenuTarget>
                            <UnstyledButton
                                styles=Styles::default().class("root", "header-tabs-user")
                                attr:data-opened=move || menu.get().then_some("")
                            >
                                <Group gap="7">
                                    <Avatar
                                        src="assets/avatar-5.png"
                                        alt=""
                                        radius="xl"
                                        size="20"
                                    />
                                    <Text
                                        weight="500"
                                        size="sm"
                                        styles=Styles::default()
                                            .style("root", "line-height:1;margin-right:3px")
                                    >
                                        "Jane Spoonfighter"
                                    </Text>
                                    <Icon
                                        icon=tb::TbChevronDownOutline
                                        width="12"
                                        height="12"
                                        style="stroke-width:1.5;"
                                    />
                                </Group>
                            </UnstyledButton>
                        </MenuTarget>
                        <MenuDropdown>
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
                </Group>
            </Container>
            <Container size="md" styles=Styles::default().class("root", "header-tabs-desktop")>
                <Tabs
                    value=active
                    variant="outline"
                    styles=Styles::default()
                        .class("list", "header-tabs-tabs-list")
                        .class("tab", "header-tabs-tab")
                >
                    <TabsList aria_label="Navigation">
                        {tabs
                            .into_iter()
                            .map(|tab| view! { <TabsTab value=tab>{tab}</TabsTab> })
                            .collect_view()}
                    </TabsList>
                    {tabs
                        .into_iter()
                        .map(|tab| {
                            view! {
                                <TabsPanel value=tab>
                                    <VisuallyHidden>{tab}</VisuallyHidden>
                                </TabsPanel>
                            }
                        })
                        .collect_view()}
                </Tabs>
            </Container>
            <Drawer
                opened=opened
                on_close=Callback::new(move |_| opened.set(false))
                size="100%"
                padding="md"
                title="Navigation"
                z_index=1000000
            >
                <div style="margin-inline:calc(-1 * var(--mantine-spacing-md))">
                    <Divider styles=Styles::default()
                        .style("root", "margin-block:var(--mantine-spacing-sm)") />
                    {tabs
                        .into_iter()
                        .map(|tab| {
                            view! {
                                <a
                                    href="#"
                                    class="header-tabs-drawer-link"
                                    on:click=move |ev| {
                                        ev.prevent_default();
                                        active.set(tab.to_owned());
                                        opened.set(false);
                                    }
                                >
                                    {tab}
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            </Drawer>
        </header>
    }
}
