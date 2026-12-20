use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn FeaturesTitle() -> impl IntoView {
    let features = [
        (
            tb::TbReceiptOffOutline,
            "Free and open source",
            "All packages are published under MIT license, you can use Mantine in any project",
        ),
        (
            tb::TbFileCodeOutline,
            "Rust based",
            "Build type-safe web applications with Rust and Leptos",
        ),
        (
            tb::TbCircleDottedOutline,
            "No annoying focus ring",
            "With new :focus-visible selector focus ring will appear only when user navigates with keyboard",
        ),
        (
            tb::TbFlameOutline,
            "Flexible",
            "Customize colors, spacing, shadows, fonts and many other settings with global theme object",
        ),
    ];
    view! {
        <div class="features-title-wrapper">
            <div class="features-title-grid">
                <div>
                    <Title styles=Styles::default().class("root", "features-title-title") order=2>
                        "A fully featured Rust components library for your next project"
                    </Title>
                    <Text color="dimmed">
                        "Build fully functional accessible web applications faster than ever – Mantine includes more than 120 customizable components for Leptos to cover you in any situation"
                    </Text>
                    <Button
                        size="lg"
                        radius="md"
                        styles=Styles::default()
                            .class("root", "features-title-gradient")
                            .style("root", "margin-top:var(--mantine-spacing-xl)")
                    >
                        "Get started"
                    </Button>
                </div>
                <SimpleGrid breakpoints=vec![(992, 2)] spacing="30">
                    {features
                        .into_iter()
                        .map(|(icon, title, description)| {
                            view! {
                                <div>
                                    <ThemeIcon
                                        size="44"
                                        radius="md"
                                        styles=Styles::default()
                                            .class("root", "features-title-gradient")
                                    >
                                        <Icon
                                            icon=icon
                                            width="26"
                                            height="26"
                                            style="stroke-width:1.5"
                                        />
                                    </ThemeIcon>
                                    <Text
                                        size="lg"
                                        weight="500"
                                        styles=Styles::default()
                                            .style("root", "margin-top:var(--mantine-spacing-sm)")
                                    >
                                        {title}
                                    </Text>
                                    <Text color="dimmed" size="sm">
                                        {description}
                                    </Text>
                                </div>
                            }
                        })
                        .collect_view()}
                </SimpleGrid>
            </div>
        </div>
    }
}
