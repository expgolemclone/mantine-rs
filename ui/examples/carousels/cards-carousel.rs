use leptos::prelude::*;
use mantine::*;

#[component]
pub fn CardsCarousel() -> impl IntoView {
    let cards = [
        (
            "assets/photo-1508193638397-1c4234db14d8.webp",
            "Best forests to visit in North America",
            "nature",
        ),
        (
            "assets/photo-1559494007-9f5847c49d94.webp",
            "Hawaii beaches review: better than you think",
            "beach",
        ),
        (
            "assets/photo-1608481337062-4093bf3ed404.webp",
            "Mountains at night: 12 best locations to enjoy the view",
            "nature",
        ),
        (
            "assets/photo-1507272931001-fc06c17e4f43.webp",
            "Aurora in Norway: when to visit for best experience",
            "nature",
        ),
        (
            "assets/photo-1510798831971-661eb04b3739.webp",
            "Best places to visit this winter",
            "tourism",
        ),
        (
            "assets/photo-1582721478779-0ae163c05a60.webp",
            "Active volcanos reviews: travel at your own risk",
            "nature",
        ),
    ];
    let query = window().match_media("(min-width: 48em)").unwrap().unwrap();
    let wide = RwSignal::new(query.matches());
    let listener = window_event_listener(leptos::ev::resize, move |_| wide.set(query.matches()));
    on_cleanup(move || listener.remove());
    view! {
        {move || {
            let (size, count) = if wide.get() { ("50%", 2) } else { ("100%", 1) };
            view! {
                <Carousel
                    slide_size=size
                    slide_gap="2"
                    align="start"
                    slides_to_scroll=count
                    previous_label="Previous slide"
                    next_label="Next slide"
                >
                    {cards
                        .into_iter()
                        .map(|(image, title, category)| {
                            view! {
                                <CarouselSlide>
                                    <Paper
                                        shadow="md"
                                        padding="xl"
                                        radius="md"
                                        styles=Styles::default()
                                            .class("root", "cards-carousel-card")
                                            .style("root", format!("background-image:url({image})"))
                                    >
                                        <div>
                                            <Text
                                                styles=Styles::default()
                                                    .class("root", "cards-carousel-category")
                                                size="xs"
                                            >
                                                {category}
                                            </Text>
                                            <Title
                                                order=3
                                                styles=Styles::default()
                                                    .class("root", "cards-carousel-title")
                                            >
                                                {title}
                                            </Title>
                                        </div>
                                        <Button variant="white" color="dark">
                                            "Read article"
                                        </Button>
                                    </Paper>
                                </CarouselSlide>
                            }
                        })
                        .collect_view()}
                </Carousel>
            }
        }}
    }
}
