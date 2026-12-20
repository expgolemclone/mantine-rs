use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn FeaturesGrid() -> impl IntoView {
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
        (
            tb::TbLockOutline,
            "Secure by default",
            "Although it still can’t fly, its jumping power is outstanding, in Alola the mushrooms on Paras don’t grow up quite right",
        ),
        (
            tb::TbMessage2Outline,
            "24/7 Support",
            "Rapidash usually can be seen casually cantering in the fields and plains, Skitty is known to chase around after its own tail",
        ),
    ];
    view! {
        <Container styles=Styles::default().class("root", "features-grid-wrapper")>
            <Title styles=Styles::default()
                .class(
                    "root",
                    "features-grid-title",
                )>"Integrate effortlessly with any technology stack"</Title>
            <Container size="560" styles=Styles::default().style("root", "padding:0")>
                <Text size="sm" styles=Styles::default().class("root", "features-grid-description")>
                    "Every once in a while, you’ll see a Golbat that’s missing some fangs. This happens when hunger drives it to try biting a Steel-type Pokémon."
                </Text>
            </Container>
            <SimpleGrid
                breakpoints=vec![(768, 2), (992, 3)]
                spacing="clamp(var(--mantine-spacing-xl),5vw,50px)"
                styles=Styles::default().style("root", "margin-top:60px")
            >
                {features
                    .into_iter()
                    .map(|(icon, title, description)| {
                        view! {
                            <div>
                                <ThemeIcon variant="light" size="40" radius="40">
                                    <Icon
                                        icon=icon
                                        width="18"
                                        height="18"
                                        style="stroke-width:1.5"
                                    />
                                </ThemeIcon>
                                <Text styles=Styles::default()
                                    .style(
                                        "root",
                                        "margin:var(--mantine-spacing-sm) 0 7px",
                                    )>{title}</Text>
                                <Text
                                    size="sm"
                                    color="dimmed"
                                    styles=Styles::default().style("root", "line-height:1.6")
                                >
                                    {description}
                                </Text>
                            </div>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </Container>
    }
}
