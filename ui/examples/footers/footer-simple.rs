use leptos::prelude::*;
use mantine::*;

#[component]
pub fn FooterSimple() -> impl IntoView {
    view! {
        <footer class="footer-simple-footer">
            <Container styles=Styles::default().class("root", "footer-simple-inner")>
                <span style="display:inline-flex;align-items:center;gap:7px;font-size:21px;font-weight:650;letter-spacing:-0.7px">
                    <img alt="" width="28" height="28" src="assets/mantine.svg" />
                    "Mantine"
                </span>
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
