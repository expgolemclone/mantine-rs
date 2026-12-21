use leptos::prelude::*;
use mantine::*;

#[component]
pub fn HeroImageRight() -> impl IntoView {
    view! {
        <div class="hero-image-right-root">
            <Container size="lg">
                <div class="hero-image-right-inner">
                    <div class="hero-image-right-content">
                        <Title styles=Styles::default()
                            .class(
                                "root",
                                "hero-image-right-title",
                            )>
                            "A "
                            <Text
                                span=true
                                inherit=true
                                gradient="linear-gradient(45deg,var(--mantine-color-pink-filled),var(--mantine-color-yellow-filled))"
                            >
                                "fully featured"
                            </Text>" Rust component library"
                        </Title>
                        <Text styles=Styles::default()
                            .class("root", "hero-image-right-description")
                            .style(
                                "root",
                                "margin-top:30px",
                            )>
                            "Build accessible web apps with Mantine and Leptos. Choose from ready-made inputs, menus, tables and layouts, then customize them with your own theme."
                        </Text>
                        <Button
                            variant="gradient"
                            size="xl"
                            styles=Styles::default()
                                .class("root", "hero-image-right-control")
                                .style(
                                    "root",
                                    "margin-top:40px;background-image:linear-gradient(45deg,var(--mantine-color-pink-filled),var(--mantine-color-yellow-filled))",
                                )
                        >
                            "Get started"
                        </Button>
                    </div>
                </div>
            </Container>
        </div>
    }
}
