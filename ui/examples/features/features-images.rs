use leptos::prelude::*;
use mantine::*;

#[component]
pub fn FeaturesImages() -> impl IntoView {
    let features = [
        (
            "assets/auditors.svg",
            "Pharmacists",
            "Azurill can be seen bouncing and playing on its big, rubbery tail",
        ),
        (
            "assets/lawyers.svg",
            "Lawyers",
            "Fans obsess over the particular length and angle of its arms",
        ),
        (
            "assets/accountants.svg",
            "Bank owners",
            "They divvy up their prey evenly among the members of their pack",
        ),
        (
            "assets/others.svg",
            "Others",
            "Phanpy uses its long nose to shower itself",
        ),
    ];
    view! {
        <Container size="700" styles=Styles::default().class("root", "features-images-wrapper")>
            <Text styles=Styles::default()
                .class("root", "features-images-sup-title")>"Use cases"</Text>
            <Title styles=Styles::default().class("root", "features-images-title") order=2>
                "PharmLand is "
                <span class="features-images-highlight">"not"</span>
                " just for pharmacists"
            </Title>
            <Container size="660" styles=Styles::default().style("root", "padding:0")>
                <Text
                    color="dimmed"
                    styles=Styles::default().class("root", "features-images-description")
                >
                    "Its lungs contain an organ that creates electricity. The crackling sound of electricity can be heard when it exhales. Azurill’s tail is large and bouncy. It is packed full of the nutrients this Pokémon needs to grow."
                </Text>
            </Container>
            <SimpleGrid
                breakpoints=vec![(576, 2)]
                spacing="50"
                styles=Styles::default().style("root", "margin-top:30px")
            >
                {features
                    .into_iter()
                    .map(|(image, title, description)| {
                        view! {
                            <div class="features-images-item">
                                <ThemeIcon
                                    variant="light"
                                    styles=Styles::default()
                                        .class("root", "features-images-item-icon")
                                    size="60"
                                    radius="md"
                                >
                                    <Image src=image.to_owned() alt=title />
                                </ThemeIcon>
                                <div>
                                    <Text
                                        weight="700"
                                        font_size="lg"
                                        styles=Styles::default()
                                            .class("root", "features-images-item-title")
                                    >
                                        {title}
                                    </Text>
                                    <Text color="dimmed">{description}</Text>
                                </div>
                            </div>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </Container>
    }
}
