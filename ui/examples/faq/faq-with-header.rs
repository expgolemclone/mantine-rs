use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn FaqWithHeader() -> impl IntoView {
    let categories = [
        (
            "Customer Support",
            "assets/photo-1508780709619-79562169bc64.webp",
        ),
        (
            "User Guides",
            "assets/photo-1516321318423-f06f85e504b3.webp",
        ),
        (
            "Sales Questions",
            "assets/photo-1543286386-713bdd548da4.webp",
        ),
    ];
    let contacts = [
        ("Email", "hello@mantine.dev", tb::TbAtOutline),
        ("Phone", "+49 (800) 335 35 35", tb::TbPhoneOutline),
        ("Address", "844 Morris Park avenue", tb::TbMapPinOutline),
        ("Working hours", "8 a.m. – 11 p.m.", tb::TbSunOutline),
    ];
    view! {
        <Container size="lg" styles=Styles::default().class("root", "faq-with-header-wrapper")>
            <div class="faq-with-header-header">
                <div>
                    <Title styles=Styles::default()
                        .class("root", "faq-with-header-title")>"Frequently Asked Questions"</Title>
                    <div class="faq-with-header-title-overlay" aria-hidden="true">
                        "FAQ"
                    </div>
                </div>
                <div class="faq-with-header-contact">
                    <Text
                        size="xl"
                        weight="500"
                        styles=Styles::default().class("root", "faq-with-header-contact-title")
                    >
                        "Contact us"
                    </Text>
                    <Stack>
                        {contacts
                            .into_iter()
                            .map(|(title, description, icon)| {
                                view! {
                                    <div class="faq-with-header-contact-row">
                                        <ThemeIcon
                                            size="40"
                                            radius="md"
                                            styles=Styles::default()
                                                .class("root", "faq-with-header-icon")
                                        >
                                            <Icon icon=icon width="24" height="24" />
                                        </ThemeIcon>
                                        <div>
                                            <Text
                                                size="xs"
                                                styles=Styles::default()
                                                    .class("root", "faq-with-header-contact-label")
                                            >
                                                {title}
                                            </Text>
                                            <Text styles=Styles::default()
                                                .class(
                                                    "root",
                                                    "faq-with-header-description",
                                                )>{description}</Text>
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </Stack>
                </div>
            </div>
            <SimpleGrid breakpoints=vec![
                (768, 3),
            ]>
                {categories
                    .into_iter()
                    .map(|(label, image)| {
                        view! {
                            <UnstyledButton styles=Styles::default()
                                .class("root", "faq-with-header-category-card")
                                .style("root", format!("background-image:url({image})"))>
                                <Overlay color="#000" opacity=0.6 z_index=1 />
                                <Text
                                    size="xl"
                                    weight="700"
                                    styles=Styles::default()
                                        .class("root", "faq-with-header-category-label")
                                        .style("root", "text-align:center")
                                >
                                    {label}
                                </Text>
                            </UnstyledButton>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </Container>
    }
}
