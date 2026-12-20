use leptos::prelude::*;
use mantine::*;

#[component]
pub fn HeroImageBackground() -> impl IntoView {
    view! {
        <div class="hero-image-background-wrapper">
            <Overlay color="#000" opacity=0.65 z_index=1 />
            <div class="hero-image-background-inner">
                <Title styles=Styles::default()
                    .class(
                        "root",
                        "hero-image-background-title",
                    )>
                    "Automated AI code reviews for "
                    <Text
                        span=true
                        inherit=true
                        styles=Styles::default().class("root", "hero-image-background-highlight")
                    >
                        "any stack"
                    </Text>
                </Title>
                <Container size="640">
                    <Text
                        size="lg"
                        styles=Styles::default().class("root", "hero-image-background-description")
                    >
                        "Build more reliable software with an AI companion. AI is also trained to detect lazy developers who do nothing and just complain on Twitter."
                    </Text>
                </Container>
                <div class="hero-image-background-controls">
                    <Button
                        styles=Styles::default().class("root", "hero-image-background-control")
                        variant="white"
                        size="lg"
                    >
                        "Get started"
                    </Button>
                    <Button
                        styles=Styles::default()
                            .class(
                                "root",
                                "hero-image-background-control hero-image-background-secondary-control",
                            )
                        size="lg"
                    >
                        "Live demo"
                    </Button>
                </div>
            </div>
        </div>
    }
}
