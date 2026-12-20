use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn HeroTitle() -> impl IntoView {
    view! {
        <div class="hero-title-wrapper">
            <Container size="700" styles=Styles::default().class("root", "hero-title-inner")>
                <h1 class="hero-title-title">
                    "A "
                    <Text
                        span=true
                        inherit=true
                        gradient="linear-gradient(45deg,var(--mantine-color-blue-6),var(--mantine-color-cyan-6))"
                    >
                        "fully featured"
                    </Text>" Rust components library"
                </h1>
                <Text
                    styles=Styles::default().class("root", "hero-title-description")
                    color="dimmed"
                >
                    "Build fully functional accessible web applications faster than ever – Mantine includes more than 120 customizable components for Leptos to cover you in any situation"
                </Text>
                <Group styles=Styles::default().class("root", "hero-title-controls")>
                    <Button
                        size="xl"
                        styles=Styles::default()
                            .class("root", "hero-title-control")
                            .style(
                                "root",
                                "background-image:linear-gradient(45deg,var(--mantine-color-blue-6),var(--mantine-color-cyan-6))",
                            )
                    >
                        "Get started"
                    </Button>
                    <Button
                        size="xl"
                        variant="default"
                        styles=Styles::default().class("root", "hero-title-control")
                        left_section=move || {
                            view! {
                                <Icon
                                    icon=tb::TbBrandGithubFilled
                                    width="20"
                                    height="20"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                        on:click=move |_| {
                            let _ = window()
                                .open_with_url_and_target_and_features(
                                    "https://github.com/expgolemclone/mantine-rs",
                                    "_blank",
                                    "noopener,noreferrer",
                                );
                        }
                    >
                        "GitHub"
                    </Button>
                </Group>
            </Container>
        </div>
    }
}
