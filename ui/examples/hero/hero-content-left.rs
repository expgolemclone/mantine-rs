use leptos::prelude::*;
use mantine::*;

#[component]
pub fn HeroContentLeft() -> impl IntoView {
    view! {
        <div class="hero-content-left-hero">
            <Overlay
                gradient="linear-gradient(180deg,rgba(0,0,0,.25) 0%,rgba(0,0,0,.65) 40%)"
                opacity=1.0
                z_index=0
            />
            <Container
                styles=Styles::default().class("root", "hero-content-left-container")
                size="md"
            >
                <Title styles=Styles::default()
                    .class(
                        "root",
                        "hero-content-left-title",
                    )>"A fully featured Rust components library"</Title>
                <Text
                    styles=Styles::default()
                        .class("root", "hero-content-left-description")
                        .style("root", "margin-top:var(--mantine-spacing-xl)")
                    size="xl"
                >
                    "Build fully functional accessible web applications faster than ever – Mantine includes more than 120 customizable components for Leptos to cover you in any situation"
                </Text>
                <Button
                    size="xl"
                    radius="xl"
                    styles=Styles::default()
                        .class("root", "hero-content-left-control")
                        .style(
                            "root",
                            "background-image:linear-gradient(45deg,var(--mantine-color-blue-6),var(--mantine-color-cyan-6))",
                        )
                >
                    "Get started"
                </Button>
            </Container>
        </div>
    }
}
