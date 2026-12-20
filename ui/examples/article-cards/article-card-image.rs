use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ArticleCardImage() -> impl IntoView {
    view! {
        <Paper
            shadow="md"
            padding="xl"
            radius="md"
            styles=Styles::default()
                .class("root", "article-card-image-card")
                .style("root", "background-image:url(assets/photo-1508193638397-1c4234db14d8.webp)")
        >
            <div>
                <Text
                    styles=Styles::default().class("root", "article-card-image-category")
                    size="xs"
                >
                    "Nature"
                </Text>
                <Title order=3 styles=Styles::default().class("root", "article-card-image-title")>
                    "Best forests to visit in North America"
                </Title>
            </div>
            <Button variant="white" color="dark">
                "Read article"
            </Button>
        </Paper>
    }
}
