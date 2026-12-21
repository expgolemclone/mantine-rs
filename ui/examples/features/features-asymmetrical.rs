use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn FeaturesAsymmetrical() -> impl IntoView {
    let features = [
        (
            tb::TbTruckOutline,
            "Free Worldwide shipping",
            "As electricity builds up inside its body, it becomes more aggressive. One theory is that the electricity.",
        ),
        (
            tb::TbCertificateOutline,
            "Best Quality Product",
            "Slakoth’s heart beats just once a minute. Whatever happens, it is content to loaf around motionless.",
        ),
        (
            tb::TbCoinOutline,
            "Very Affordable Pricing",
            "Thought to have gone extinct, Relicanth was given a name that is a variation of the name of the person who discovered.",
        ),
    ];
    view! {
        <Container size="lg" styles=Styles::default().style("root", "margin-block:30px")>
            <SimpleGrid breakpoints=vec![(768, 3)] spacing="50">
                {features
                    .into_iter()
                    .map(|(icon, title, description)| {
                        view! {
                            <div class="features-asymmetrical-feature">
                                <div class="features-asymmetrical-overlay"></div>
                                <div class="features-asymmetrical-content">
                                    <span class="features-asymmetrical-icon">
                                        <Icon
                                            icon=icon
                                            width="38"
                                            height="38"
                                            style="stroke-width:1.5"
                                        />
                                    </span>
                                    <Text
                                        weight="700"
                                        font_size="lg"
                                        styles=Styles::default()
                                            .class("root", "features-asymmetrical-title")
                                            .style("root", "margin:5px 0 var(--mantine-spacing-xs)")
                                    >
                                        {title}
                                    </Text>
                                    <Text color="dimmed" font_size="sm">
                                        {description}
                                    </Text>
                                </div>
                            </div>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </Container>
    }
}
