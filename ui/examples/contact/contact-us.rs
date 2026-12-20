use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn ContactUs() -> impl IntoView {
    let contacts = [
        ("Email", "hello@mantine.dev", tb::TbAtOutline),
        ("Phone", "+49 (800) 335 35 35", tb::TbPhoneOutline),
        ("Address", "844 Morris Park avenue", tb::TbMapPinOutline),
        ("Working hours", "8 a.m. – 11 p.m.", tb::TbSunOutline),
    ];
    view! {
        <div class="contact-us-wrapper">
            <SimpleGrid breakpoints=vec![(768, 2)] spacing="50">
                <div>
                    <Title styles=Styles::default()
                        .class("root", "contact-us-title")>"Contact us"</Title>
                    <Text styles=Styles::default()
                        .class("root", "contact-us-description")
                        .style(
                            "root",
                            "margin:var(--mantine-spacing-sm) 0 30px",
                        )>"Leave your email and we will get back to you within 24 hours"</Text>
                    <Stack>
                        {contacts
                            .into_iter()
                            .map(|(title, description, icon)| {
                                view! {
                                    <Flex
                                        gap="md"
                                        align="center"
                                        styles=Styles::default()
                                            .style("root", "color:var(--mantine-color-white)")
                                    >
                                        <Icon icon=icon width="24" height="24" />
                                        <div>
                                            <Text size="xs" color="blue.0">
                                                {title}
                                            </Text>
                                            <Text>{description}</Text>
                                        </div>
                                    </Flex>
                                }
                            })
                            .collect_view()}
                    </Stack>
                    <Flex
                        gap="md"
                        styles=Styles::default()
                            .style("root", "margin-top:var(--mantine-spacing-xl)")
                    >
                        <ActionIcon
                            size="28"
                            styles=Styles::default().class("root", "contact-us-social")
                            variant="transparent"
                            attr:aria-label="Twitter"
                        >
                            <Icon
                                icon=tb::TbBrandTwitterOutline
                                width="22"
                                height="22"
                                style="stroke-width:1.5;"
                            />
                        </ActionIcon>
                        <ActionIcon
                            size="28"
                            styles=Styles::default().class("root", "contact-us-social")
                            variant="transparent"
                            attr:aria-label="YouTube"
                        >
                            <Icon
                                icon=tb::TbBrandYoutubeOutline
                                width="22"
                                height="22"
                                style="stroke-width:1.5;"
                            />
                        </ActionIcon>
                        <ActionIcon
                            size="28"
                            styles=Styles::default().class("root", "contact-us-social")
                            variant="transparent"
                            attr:aria-label="Instagram"
                        >
                            <Icon
                                icon=tb::TbBrandInstagramOutline
                                width="22"
                                height="22"
                                style="stroke-width:1.5;"
                            />
                        </ActionIcon>
                    </Flex>
                </div>
                <form class="contact-us-form" on:submit=move |ev| ev.prevent_default()>
                    <TextInput
                        label="Email"
                        input_type="email"
                        placeholder="your@email.com"
                        required=true
                        radius="md"
                        styles=Styles::default()
                            .class("input", "contact-us-input")
                            .class("label", "contact-us-input-label")
                    />
                    <TextInput
                        label="Name"
                        placeholder="John Doe"
                        radius="md"
                        styles=Styles::default()
                            .class("input", "contact-us-input")
                            .class("label", "contact-us-input-label")
                            .style("root", "margin-top:var(--mantine-spacing-md)")
                    />
                    <Textarea
                        required=true
                        label="Your message"
                        placeholder="I want to order your goods"
                        rows=4
                        radius="md"
                        styles=Styles::default()
                            .class("input", "contact-us-input")
                            .class("label", "contact-us-input-label")
                            .style("root", "margin-top:var(--mantine-spacing-md)")
                    />
                    <Flex
                        justify="flex-end"
                        styles=Styles::default()
                            .style("root", "margin-top:var(--mantine-spacing-md)")
                    >
                        <Button
                            button_type="submit"
                            styles=Styles::default().class("root", "contact-us-control")
                            radius="md"
                        >
                            "Send message"
                        </Button>
                    </Flex>
                </form>
            </SimpleGrid>
        </div>
    }
}
