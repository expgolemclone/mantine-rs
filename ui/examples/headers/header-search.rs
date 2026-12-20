use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn HeaderSearch() -> impl IntoView {
    let opened = RwSignal::new(false);
    let links = ["Features", "Pricing", "Learn", "Community"];
    view! {
        <header class="header-search-header">
            <div class="header-search-inner">
                <Group>
                    <Burger
                        opened=opened
                        on:click=move |_| opened.update(|v| *v = !*v)
                        size="sm"
                        styles=Styles::default().class("root", "header-search-burger")
                        attr:aria-label="Toggle navigation"
                        attr:aria-expanded=move || opened.get().to_string()
                    />
                    <span style="display:inline-flex;align-items:center;gap:7px;font-size:21px;font-weight:650;letter-spacing:-0.7px">
                        <img alt="" width="28" height="28" src="assets/mantine.svg" />
                        "Mantine"
                    </span>
                </Group>
                <Group>
                    <Group
                        gap="5"
                        styles=Styles::default()
                            .class("root", "header-search-desktop")
                            .style("root", "margin-left:50px")
                    >
                        {links
                            .into_iter()
                            .map(|label| {
                                view! {
                                    <a
                                        class="header-search-link"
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
                    </Group>
                    <Autocomplete
                        placeholder="Search"
                        aria_label="Search"
                        left_section=move || {
                            view! {
                                <Icon
                                    icon=tb::TbSearchOutline
                                    width="16"
                                    height="16"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                        data=choices([
                            "Leptos",
                            "Angular",
                            "Vue",
                            "Next.js",
                            "Riot.js",
                            "Svelte",
                            "Blitz.js",
                        ])
                        styles=Styles::default().class("root", "header-search-search")
                    />
                </Group>
            </div>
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
                    <Autocomplete
                        placeholder="Search"
                        aria_label="Search"
                        left_section=move || {
                            view! {
                                <Icon
                                    icon=tb::TbSearchOutline
                                    width="16"
                                    height="16"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                        data=choices([
                            "Leptos",
                            "Angular",
                            "Vue",
                            "Next.js",
                            "Riot.js",
                            "Svelte",
                            "Blitz.js",
                        ])
                        styles=Styles::default()
                            .style(
                                "root",
                                "margin:0 var(--mantine-spacing-md) var(--mantine-spacing-sm)",
                            )
                    />
                    {links
                        .into_iter()
                        .map(|label| {
                            view! {
                                <a
                                    class="header-search-link"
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
                </div>
            </Drawer>
        </header>
    }
}
