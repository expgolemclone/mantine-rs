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
                                gradient="linear-gradient(45deg,var(--mantine-color-pink-6),var(--mantine-color-yellow-6))"
                            >
                                "fully featured"
                            </Text>" Rust components library"
                        </Title>
                        <Text styles=Styles::default()
                            .class("root", "hero-image-right-description")
                            .style(
                                "root",
                                "margin-top:30px",
                            )>
                            "Build fully functional accessible web applications faster than ever – Mantine includes more than 120 customizable components for Leptos to cover you in any situation"
                        </Text>
                        <Button
                            size="xl"
                            styles=Styles::default()
                                .class("root", "hero-image-right-control")
                                .style(
                                    "root",
                                    "margin-top:40px;background-image:linear-gradient(45deg,var(--mantine-color-pink-6),var(--mantine-color-yellow-6))",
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
