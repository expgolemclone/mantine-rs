use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn FeaturesCards() -> impl IntoView {
    let features = [
        (
            tb::TbGaugeOutline,
            "Extreme performance",
            "This dust is actually a powerful poison that will even make a pro wrestler sick, Regice cloaks itself with frigid air of -328 degrees Fahrenheit",
        ),
        (
            tb::TbUserOutline,
            "Privacy focused",
            "People say it can run at the same speed as lightning striking, Its icy body is so cold, it will not melt even if it is immersed in magma",
        ),
        (
            tb::TbCookieOutline,
            "No third parties",
            "They’re popular, but they’re rare. Trainers who show them off recklessly may be targeted by thieves",
        ),
    ];
    view! {
        <Container
            size="lg"
            styles=Styles::default().style("root", "padding-block:var(--mantine-spacing-xl)")
        >
            <Center>
                <Badge variant="filled" size="lg">
                    "Best company ever"
                </Badge>
            </Center>
            <Title
                order=2
                styles=Styles::default()
                    .class("root", "features-cards-title")
                    .style("root", "text-align:center;margin-top:var(--mantine-spacing-sm)")
            >
                "Integrate effortlessly with any technology stack"
            </Title>
            <Text
                color="dimmed"
                styles=Styles::default()
                    .class("root", "features-cards-description")
                    .style("root", "text-align:center;margin-top:var(--mantine-spacing-md)")
            >
                "Every once in a while, you’ll see a Golbat that’s missing some fangs. This happens when hunger drives it to try biting a Steel-type Pokémon."
            </Text>
            <SimpleGrid
                breakpoints=vec![(992, 3)]
                spacing="xl"
                styles=Styles::default().style("root", "margin-top:50px")
            >
                {features
                    .into_iter()
                    .map(|(icon, title, description)| {
                        view! {
                            <Card
                                shadow="md"
                                radius="md"
                                styles=Styles::default().class("root", "features-cards-card")
                                padding="xl"
                            >
                                <Icon
                                    icon=icon
                                    width="50"
                                    height="50"
                                    style="stroke-width:1.5;color:var(--mantine-color-blue-6)"
                                />
                                <Text
                                    font_size="lg"
                                    weight="500"
                                    styles=Styles::default()
                                        .class("root", "features-cards-card-title")
                                        .style("root", "margin-top:var(--mantine-spacing-md)")
                                >
                                    {title}
                                </Text>
                                <Text
                                    font_size="sm"
                                    color="dimmed"
                                    styles=Styles::default()
                                        .style("root", "margin-top:var(--mantine-spacing-sm)")
                                >
                                    {description}
                                </Text>
                            </Card>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </Container>
    }
}
