use leptos::prelude::*;
use mantine::*;

#[component]
pub fn HeroText() -> impl IntoView {
    view! {
        <Container styles=Styles::default().class("root", "hero-text-wrapper") size="1400">
            {["left:0;top:0", "left:60px;top:0", "left:0;top:140px", "right:0;top:60px"]
                .into_iter()
                .map(|position| {
                    view! { <div aria-hidden="true" class="hero-text-dots" style=position></div> }
                })
                .collect_view()}
            <div class="hero-text-inner">
                <Title styles=Styles::default()
                    .class(
                        "root",
                        "hero-text-title",
                    )>
                    "Automated AI "
                    <Text
                        span=true
                        inherit=true
                        styles=Styles::default().class("root", "hero-text-highlight")
                    >
                        "code reviews"
                    </Text>" for any stack"
                </Title>
                <Container styles=Styles::default().style("root", "padding:0") size="600">
                    <Text
                        size="lg"
                        color="dimmed"
                        styles=Styles::default().class("root", "hero-text-description")
                    >
                        "Build more reliable software with an AI companion. AI is also trained to detect lazy developers who do nothing and just complain on Twitter."
                    </Text>
                </Container>
                <div class="hero-text-controls">
                    <Button
                        styles=Styles::default().class("root", "hero-text-control")
                        size="lg"
                        variant="default"
                        color="gray"
                    >
                        "Book a demo"
                    </Button>
                    <Button styles=Styles::default().class("root", "hero-text-control") size="lg">
                        "Purchase a license"
                    </Button>
                </div>
            </div>
        </Container>
    }
}
