use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ArticlesCardsGrid() -> impl IntoView {
    let articles = [
        (
            "Top 10 places to visit in Norway this summer",
            "assets/photo-1527004013197-933c4bb611b3.webp",
            "August 18, 2022",
        ),
        (
            "Best forests to visit in North America",
            "assets/photo-1448375240586-882707db888b.webp",
            "August 27, 2022",
        ),
        (
            "Hawaii beaches review: better than you think",
            "assets/photo-1507525428034-b723cf961d3e.webp",
            "September 9, 2022",
        ),
        (
            "Mountains at night: 12 best locations to enjoy the view",
            "assets/photo-1519681393784-d120267933ba.webp",
            "September 12, 2022",
        ),
    ];
    view! {
        <Container styles=Styles::default()
            .style("root", "padding-block:var(--mantine-spacing-xl)")>
            <SimpleGrid
                breakpoints=vec![(768, 2)]
                spacing="var(--article-spacing, var(--mantine-spacing-md))"
                styles=Styles::default().class("root", "articles-cards-grid-layout")
            >
                {articles
                    .into_iter()
                    .map(|(title, image, date)| {
                        view! {
                            <a
                                href="#"
                                style="color:inherit;text-decoration:none"
                                on:click=move |ev| ev.prevent_default()
                            >
                                <Card
                                    padding="md"
                                    radius="md"
                                    styles=Styles::default()
                                        .class("root", "articles-cards-grid-card")
                                >
                                    <AspectRatio ratio=1.7777778>
                                        <Image src=image.to_owned() alt=title radius="md" />
                                    </AspectRatio>
                                    <Text styles=Styles::default()
                                        .class("root", "articles-cards-grid-date")>{date}</Text>
                                    <Text styles=Styles::default()
                                        .class("root", "articles-cards-grid-title")>{title}</Text>
                                </Card>
                            </a>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </Container>
    }
}
