use leptos::prelude::*;
use mantine::*;

#[component]
pub fn HeaderSimple() -> impl IntoView {
    let opened = RwSignal::new(false);
    let links = ["Features", "Pricing", "Learn", "Community"];
    let active = RwSignal::new(links[0]);
    view! {
        <header class="header-simple-header">
            <Container size="md" styles=Styles::default().class("root", "header-simple-inner")>
                <span style="display:inline-flex;align-items:center;gap:7px;font-size:21px;font-weight:650;letter-spacing:-0.7px">
                    <img alt="" width="28" height="28" src="assets/mantine.svg" />
                    "Mantine"
                </span>
                <Group gap="5" styles=Styles::default().class("root", "header-simple-desktop")>
                    {links
                        .into_iter()
                        .map(|label| {
                            view! {
                                <a
                                    class="header-simple-link"
                                    href="#"
                                    data-active=move || (active.get() == label).then_some("")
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
                </Group>
                <Burger
                    opened=opened
                    on:click=move |_| opened.update(|v| *v = !*v)
                    size="sm"
                    styles=Styles::default().class("root", "header-simple-burger")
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
                    {links
                        .into_iter()
                        .map(|label| {
                            view! {
                                <a
                                    class="header-simple-link"
                                    href="#"
                                    data-active=move || (active.get() == label).then_some("")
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
                </div>
            </Drawer>
        </header>
    }
}
