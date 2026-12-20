use leptos::prelude::*;
use mantine::*;

#[component]
pub fn NotFoundImage() -> impl IntoView {
    view! {
        <Container styles=Styles::default().class("root", "not-found-image-root")>
            <SimpleGrid spacing="clamp(40px, 6vw, 80px)" breakpoints=vec![(768, 2)]>
                <Image
                    src=String::from("assets/not-found-image.svg")
                    styles=Styles::default().class("root", "not-found-image-mobile-image")
                    alt="Page not found"
                />
                <div>
                    <Title styles=Styles::default()
                        .class("root", "not-found-image-title")>"Something is not right..."</Title>
                    <Text color="dimmed" size="lg">
                        "Page you are trying to open does not exist. You may have mistyped the address, or the page has been moved to another URL. If you think this is an error contact support."
                    </Text>
                    <Button
                        variant="outline"
                        size="md"
                        styles=Styles::default()
                            .class("root", "not-found-image-control")
                            .style("root", "margin-top:var(--mantine-spacing-xl)")
                    >
                        "Get back to home page"
                    </Button>
                </div>
                <Image
                    src=String::from("assets/not-found-image.svg")
                    styles=Styles::default().class("root", "not-found-image-desktop-image")
                    alt="Page not found"
                />
            </SimpleGrid>
        </Container>
    }
}
