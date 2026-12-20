use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn HeaderMegaMenu() -> impl IntoView {
    let opened = RwSignal::new(false);
    let expanded = RwSignal::new(false);
    let features = [
        (
            tb::TbCodeOutline,
            "Open source",
            "This Pokémon’s cry is very loud and distracting",
        ),
        (
            tb::TbCoinOutline,
            "Free for everyone",
            "The fluid of Smeargle’s tail secretions changes",
        ),
        (
            tb::TbBookOutline,
            "Documentation",
            "Yanma is capable of seeing 360 degrees without",
        ),
        (
            tb::TbFingerprintOutline,
            "Security",
            "The shell’s rounded shape and the grooves on its.",
        ),
        (
            tb::TbChartPie3Outline,
            "Analytics",
            "This Pokémon uses its flying ability to quickly chase",
        ),
        (
            tb::TbNotificationOutline,
            "Notifications",
            "Combusken battles with the intensely hot flames it spews",
        ),
    ];
    let items = move || {
        features.into_iter().map(|(icon,title,description)|view! {
            <UnstyledButton styles=Styles::default().class("root", "header-mega-menu-sub-link")>
                <Group wrap="nowrap" align="flex-start">
                    <ThemeIcon size="34" variant="default" radius="md">
                        <Icon
                            icon=icon
                            width="22"
                            height="22"
                            style="color:var(--mantine-color-blue-6)"
                        />
                    </ThemeIcon>
                    <div>
                        <Text size="sm" weight="500">
                            {title}
                        </Text>
                        <Text size="xs" color="dimmed">
                            {description}
                        </Text>
                    </div>
                </Group>
            </UnstyledButton>
        }).collect_view()
    };
    view! {
        <div style="padding-bottom:120px">
            <header class="header-mega-menu-header">
                <Group
                    justify="space-between"
                    styles=Styles::default().style("root", "height:100%")
                >
                    <span style="display:inline-flex;align-items:center;gap:7px;font-size:21px;font-weight:650;letter-spacing:-0.7px">
                        <img alt="" width="28" height="28" src="assets/mantine.svg" />
                        "Mantine"
                    </span>
                    <Group
                        gap="0"
                        styles=Styles::default()
                            .class("root", "header-mega-menu-desktop")
                            .style("root", "height:100%")
                    >
                        <a href="#" class="header-mega-menu-link">
                            "Home"
                        </a>
                        <HoverCard
                            width="600"
                            position="bottom"
                            radius="md"
                            shadow="md"
                            styles=Styles::default().style("dropdown", "overflow:hidden")
                        >
                            <HoverCardTarget>
                                <UnstyledButton styles=Styles::default()
                                    .class("root", "header-mega-menu-link")>
                                    <Center inline=true>
                                        <span style="margin-right:5px">"Features"</span>
                                        <Icon
                                            icon=tb::TbChevronDownOutline
                                            width="16"
                                            height="16"
                                            style="stroke-width:1.5;color:var(--mantine-color-blue-6)"
                                        />
                                    </Center>
                                </UnstyledButton>
                            </HoverCardTarget>
                            <HoverCardDropdown>
                                <Group
                                    justify="space-between"
                                    styles=Styles::default()
                                        .style("root", "padding-inline:var(--mantine-spacing-md)")
                                >
                                    <Text weight="500">"Features"</Text>
                                    <Anchor href="#" size="xs">
                                        "View all"
                                    </Anchor>
                                </Group>
                                <Divider styles=Styles::default()
                                    .style("root", "margin-block:var(--mantine-spacing-sm)") />
                                <SimpleGrid cols=2 spacing="0">
                                    {items()}
                                </SimpleGrid>
                                <div class="header-mega-menu-dropdown-footer">
                                    <Group justify="space-between">
                                        <div>
                                            <Text weight="500" size="sm">
                                                "Get started"
                                            </Text>
                                            <Text size="xs" color="dimmed">
                                                "Their food sources have decreased, and their numbers"
                                            </Text>
                                        </div>
                                        <Button variant="default">"Get started"</Button>
                                    </Group>
                                </div>
                            </HoverCardDropdown>
                        </HoverCard>
                        <a href="#" class="header-mega-menu-link">
                            "Learn"
                        </a>
                        <a href="#" class="header-mega-menu-link">
                            "Academy"
                        </a>
                    </Group>
                    <Group styles=Styles::default().class("root", "header-mega-menu-desktop")>
                        <Button variant="default">"Log in"</Button>
                        <Button>"Sign up"</Button>
                    </Group>
                    <Burger
                        opened=opened
                        on:click=move |_| opened.update(|v| *v = !*v)
                        size="md"
                        styles=Styles::default().class("root", "header-mega-menu-burger")
                        attr:aria-label="Toggle navigation"
                        attr:aria-expanded=move || opened.get().to_string()
                    />
                </Group>
            </header>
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
                    <a
                        href="#"
                        class="header-mega-menu-link"
                        on:click=move |ev| {
                            ev.prevent_default();
                            opened.set(false);
                        }
                    >
                        "Home"
                    </a>
                    <UnstyledButton
                        styles=Styles::default().class("root", "header-mega-menu-link")
                        on:click=move |_| expanded.update(|v| *v = !*v)
                        attr:aria-expanded=move || expanded.get().to_string()
                    >
                        <Center inline=true>
                            <span style="margin-right:5px">"Features"</span>
                            <Icon
                                icon=tb::TbChevronDownOutline
                                width="16"
                                height="16"
                                style="stroke-width:1.5;color:var(--mantine-color-blue-6)"
                            />
                        </Center>
                    </UnstyledButton>
                    <Collapse expanded=expanded>{items()}</Collapse>
                    {["Learn", "Academy"]
                        .into_iter()
                        .map(|label| {
                            view! {
                                <a
                                    class="header-mega-menu-link"
                                    href="#"
                                    on:click=move |ev| {
                                        ev.prevent_default();
                                        opened.set(false);
                                    }
                                >
                                    {label}
                                </a>
                            }
                        })
                        .collect_view()}
                    <Divider styles=Styles::default()
                        .style("root", "margin-block:var(--mantine-spacing-sm)") />
                    <Group
                        justify="center"
                        grow=true
                        styles=Styles::default()
                            .style(
                                "root",
                                "padding:0 var(--mantine-spacing-md) var(--mantine-spacing-xl)",
                            )
                    >
                        <Button variant="default">"Log in"</Button>
                        <Button>"Sign up"</Button>
                    </Group>
                </div>
            </Drawer>
        </div>
    }
}
