use leptos::prelude::*;
use mantine::*;

#[component]
pub fn NotFoundTitle() -> impl IntoView {
    view! {
        <Container styles=Styles::default().class("root", "not-found-title-root")>
            <div class="not-found-title-label">"404"</div>
            <Title styles=Styles::default()
                .class("root", "not-found-title-title")>"You have found a secret place."</Title>
            <Text
                color="dimmed"
                size="lg"
                styles=Styles::default()
                    .class("root", "not-found-title-description")
                    .style("root", "text-align:center")
            >
                "Unfortunately, this is only a 404 page. You may have mistyped the address, or the page has been moved to another URL."
            </Text>
            <Center>
                <Button variant="subtle" size="md">
                    "Take me back to home page"
                </Button>
            </Center>
        </Container>
    }
}
