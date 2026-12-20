use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn GetInTouch() -> impl IntoView {
    let contacts = [
        ("Email", "hello@mantine.dev", tb::TbAtOutline),
        ("Phone", "+49 (800) 335 35 35", tb::TbPhoneOutline),
        ("Address", "844 Morris Park avenue", tb::TbMapPinOutline),
        ("Working hours", "8 a.m. – 11 p.m.", tb::TbSunOutline),
    ];
    view! {
        <Paper shadow="md" radius="lg">
            <div class="get-in-touch-wrapper">
                <div class="get-in-touch-contacts" style="background-image:url(assets/contact.svg)">
                    <Text
                        size="lg"
                        weight="700"
                        styles=Styles::default().class("root", "get-in-touch-title")
                        color="#fff"
                    >
                        "Contact information"
                    </Text>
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
                </div>
                <form class="get-in-touch-form" on:submit=move |ev| ev.prevent_default()>
                    <Text
                        size="lg"
                        weight="700"
                        styles=Styles::default().class("root", "get-in-touch-title")
                    >
                        "Get in touch"
                    </Text>
                    <div class="get-in-touch-fields">
                        <SimpleGrid breakpoints=vec![(768, 2)]>
                            <TextInput label="Your name" placeholder="Your name" />
                            <TextInput
                                label="Your email"
                                input_type="email"
                                placeholder="hello@mantine.dev"
                                required=true
                            />
                        </SimpleGrid>
                        <TextInput
                            label="Subject"
                            placeholder="Subject"
                            required=true
                            styles=Styles::default()
                                .style("root", "margin-top:var(--mantine-spacing-md)")
                        />
                        <Textarea
                            label="Your message"
                            placeholder="Please include all relevant information"
                            rows=3
                            styles=Styles::default()
                                .style("root", "margin-top:var(--mantine-spacing-md)")
                        />
                        <Flex
                            justify="flex-end"
                            styles=Styles::default()
                                .style("root", "margin-top:var(--mantine-spacing-md)")
                        >
                            <Button
                                button_type="submit"
                                styles=Styles::default().class("root", "get-in-touch-control")
                            >
                                "Send message"
                            </Button>
                        </Flex>
                    </div>
                </form>
            </div>
        </Paper>
    }
}
