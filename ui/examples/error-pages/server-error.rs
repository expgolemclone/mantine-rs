use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ServerError() -> impl IntoView {
    view! {
        <div class="server-error-root">
            <Container>
                <div class="server-error-label">"500"</div>
                <Title styles=Styles::default()
                    .class("root", "server-error-title")>"Something bad just happened..."</Title>
                <Text
                    size="lg"
                    styles=Styles::default()
                        .class("root", "server-error-description")
                        .style("root", "text-align:center")
                >
                    "Our servers could not handle your request. Don't worry, our development team was already notified. Try refreshing the page."
                </Text>
                <Center>
                    <Button
                        variant="white"
                        size="md"
                        on:click=move |_| {
                            let _ = window().location().reload();
                        }
                    >
                        "Refresh the page"
                    </Button>
                </Center>
            </Container>
        </div>
    }
}
