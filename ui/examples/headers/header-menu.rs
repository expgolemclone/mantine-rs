use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn HeaderMenu() -> impl IntoView {
    let opened = RwSignal::new(false);
    let links: [(&str, &[&str]); 5] = [
        ("Features", &[]),
        (
            "Learn",
            &["Documentation", "Resources", "Community", "Blog"],
        ),
        ("About", &[]),
        ("Pricing", &[]),
        ("Support", &["FAQ", "Book a demo", "Forums"]),
    ];
    view! {
        <header class="header-menu-header">
            <Container size="md">
                <div class="header-menu-inner">
                    <span style="display:inline-flex;align-items:center;gap:7px;font-size:21px;font-weight:650;letter-spacing:-0.7px">
                        <img alt="" width="28" height="28" src="assets/mantine.svg" />
                        "Mantine"
                    </span>
                    <Group gap="5" styles=Styles::default().class("root", "header-menu-desktop")>
                        {links
                            .into_iter()
                            .map(|(label, items)| {
                                if items.is_empty() {
                                    view! {
                                        <a
                                            class="header-menu-link"
                                            href="#"
                                            on:click=move |ev| {
                                                ev.prevent_default();
                                                opened.set(false);
                                            }
                                        >
                                            {label}
                                        </a>
                                    }
                                        .into_any()
                                } else {
                                    view! {
                                        <Menu hover=true width="185">
                                            <MenuTarget>
                                                <UnstyledButton styles=Styles::default()
                                                    .class("root", "header-menu-link")>
                                                    <Center inline=true>
                                                        <span class="header-menu-link-label">{label}</span>
                                                        <Icon
                                                            icon=tb::TbChevronDownOutline
                                                            width="14"
                                                            height="14"
                                                            style="stroke-width:1.5;"
                                                        />
                                                    </Center>
                                                </UnstyledButton>
                                            </MenuTarget>
                                            <MenuDropdown>
                                                {items
                                                    .iter()
                                                    .map(|&item| view! { <MenuItem>{item}</MenuItem> })
                                                    .collect_view()}
                                            </MenuDropdown>
                                        </Menu>
                                    }
                                        .into_any()
                                }
                            })
                            .collect_view()}
                    </Group>
                    <Burger
                        opened=opened
                        on:click=move |_| opened.update(|v| *v = !*v)
                        size="sm"
                        styles=Styles::default().class("root", "header-menu-burger")
                        attr:aria-label="Toggle navigation"
                        attr:aria-expanded=move || opened.get().to_string()
                    />
                </div>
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
                    {links
                        .into_iter()
                        .map(|(label, items)| {
                            let expanded = RwSignal::new(false);
                            if items.is_empty() {
                                view! {
                                    <a
                                        class="header-menu-link"
                                        href="#"
                                        on:click=move |ev| {
                                            ev.prevent_default();
                                            opened.set(false);
                                        }
                                    >
                                        {label}
                                    </a>
                                }
                                    .into_any()
                            } else {
                                view! {
                                    <UnstyledButton
                                        styles=Styles::default().class("root", "header-menu-link")
                                        on:click=move |_| expanded.update(|v| *v = !*v)
                                        attr:aria-expanded=move || expanded.get().to_string()
                                    >
                                        <Center inline=true>
                                            <span class="header-menu-link-label">{label}</span>
                                            <Icon
                                                icon=tb::TbChevronDownOutline
                                                width="14"
                                                height="14"
                                                style="stroke-width:1.5;"
                                            />
                                        </Center>
                                    </UnstyledButton>
                                    <Collapse expanded=expanded>
                                        {items
                                            .iter()
                                            .map(|&item| {
                                                view! {
                                                    <a
                                                        href="#"
                                                        class="header-menu-sub-link"
                                                        on:click=move |ev| {
                                                            ev.prevent_default();
                                                            opened.set(false);
                                                        }
                                                    >
                                                        {item}
                                                    </a>
                                                }
                                            })
                                            .collect_view()}
                                    </Collapse>
                                }
                                    .into_any()
                            }
                        })
                        .collect_view()}
                </div>
            </Drawer>
        </header>
    }
}
