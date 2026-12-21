use crate::logo::MantineLogo;
use leptos::prelude::*;
use mantine::*;

#[component]
pub fn DoubleHeader() -> impl IntoView {
    let opened = RwSignal::new(false);
    let secondary = ["Privacy & Security", "Account settings", "Support options"];
    let primary = [
        "Book a demo",
        "Documentation",
        "Community",
        "Academy",
        "Forums",
    ];
    let active = RwSignal::new(primary[0]);
    view! {
        <header class="double-header-header">
            <Container styles=Styles::default().class("root", "double-header-inner")>
                <MantineLogo style="height:34px" />
                <div class="double-header-links double-header-desktop">
                    <Group justify="flex-end">
                        {secondary
                            .into_iter()
                            .map(|label| {
                                view! {
                                    <Anchor
                                        href="#"
                                        styles=Styles::default()
                                            .class("root", "double-header-secondary-link")
                                        on:click=move |ev| ev.prevent_default()
                                    >
                                        {label}
                                    </Anchor>
                                }
                            })
                            .collect_view()}
                    </Group>
                    <Group
                        justify="flex-end"
                        gap="0"
                        styles=Styles::default().class("root", "double-header-main-links")
                    >
                        {primary
                            .into_iter()
                            .map(|label| {
                                view! {
                                    <Anchor
                                        href="#"
                                        styles=Styles::default()
                                            .class("root", "double-header-main-link")
                                        attr:data-active=move || {
                                            (active.get() == label).then_some("")
                                        }
                                        on:click=move |ev| {
                                            ev.prevent_default();
                                            active.set(label);
                                        }
                                    >
                                        {label}
                                    </Anchor>
                                }
                            })
                            .collect_view()}
                    </Group>
                </div>
                <Burger
                    opened=opened
                    on:click=move |_| opened.update(|v| *v = !*v)
                    size="sm"
                    styles=Styles::default().class("root", "double-header-burger")
                    attr:aria-label="Toggle navigation"
                    attr:aria-expanded=move || opened.get().to_string()
                />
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
                    {primary
                        .into_iter()
                        .map(|label| {
                            view! {
                                <a
                                    class="double-header-drawer-link"
                                    href="#"
                                    on:click=move |ev| {
                                        ev.prevent_default();
                                        active.set(label);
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
                    {secondary
                        .into_iter()
                        .map(|label| {
                            view! {
                                <a
                                    class="double-header-drawer-link"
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
