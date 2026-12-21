use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn CarouselCard() -> impl IntoView {
    let images = [
        "assets/photo-1598928506311-c55ded91a20c.webp",
        "assets/photo-1567767292278-a4f21aa2d36e.webp",
        "assets/photo-1605774337664-7a846e9cdf17.webp",
        "assets/photo-1554995207-c18c203602cb.webp",
        "assets/photo-1616486029423-aaa4789e8c9a.webp",
    ];
    view! {
        <Card radius="md" with_border=true padding="xl">
            <CardSection>
                <Carousel
                    with_indicators=true
                    looping=true
                    previous_label="Previous slide"
                    next_label="Next slide"
                    styles=Styles::default()
                        .class("root", "carousel-card-carousel")
                        .class("controls", "carousel-card-carousel-controls")
                        .class("indicator", "carousel-card-carousel-indicator")
                >
                    {images
                        .into_iter()
                        .enumerate()
                        .map(|(i, image)| {
                            view! {
                                <CarouselSlide>
                                    <Image
                                        src=image.to_owned()
                                        height="220"
                                        alt=format!("Slide {}", i + 1)
                                    />
                                </CarouselSlide>
                            }
                        })
                        .collect_view()}
                </Carousel>
            </CardSection>
            <Group
                justify="space-between"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-lg)")
            >
                <Text weight="500" font_size="lg">
                    "Forde, Norway"
                </Text>
                <Group gap="5">
                    <Icon
                        icon=tb::TbStarFilled
                        width="16"
                        height="16"
                        style="stroke-width:1.5;color:var(--mantine-color-yellow-6)"
                    />
                    <Text font_size="sm" weight="600">
                        "4.78"
                    </Text>
                </Group>
            </Group>
            <Text
                font_size="sm"
                color="dimmed"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-sm)")
            >
                "Relax, rejuvenate and unplug in this unique contemporary Birdbox. Feel close to nature in ultimate comfort. Enjoy the view of the epic mountain range of Blegja and the Førdefjord."
            </Text>
            <Group
                justify="space-between"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                <div>
                    <Text
                        font_size="xl"
                        span=true
                        weight="500"
                        styles=Styles::default().class("root", "carousel-card-price")
                    >
                        "397$"
                    </Text>
                    <Text span=true font_size="sm" color="dimmed">
                        " / night"
                    </Text>
                </div>
                <Button radius="md">"Book now"</Button>
            </Group>
        </Card>
    }
}
