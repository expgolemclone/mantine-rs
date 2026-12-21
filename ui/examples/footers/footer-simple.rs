use crate::logo::MantineLogo;
use leptos::prelude::*;
use mantine::*;

#[component]
pub fn FooterSimple() -> impl IntoView {
    view! {
        <footer class="footer-simple-footer">
            <Container styles=Styles::default().class("root", "footer-simple-inner")>
                <MantineLogo />
                <Group styles=Styles::default()
                    .class(
                        "root",
                        "footer-simple-links",
                    )>
                    {["Contact", "Privacy", "Blog", "Careers"]
                        .into_iter()
                        .map(|label| {
                            view! {
                                <Anchor
                                    href="#"
                                    color="dimmed"
                                    size="sm"
                                    on:click=move |ev| ev.prevent_default()
                                >
                                    {label}
                                </Anchor>
                            }
                        })
                        .collect_view()}
                </Group>
            </Container>
        </footer>
    }
}
