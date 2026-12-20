use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn ImageCard() -> impl IntoView {
    view! {
        <a
            href="https://mantine.dev/"
            target="_blank"
            rel="noreferrer"
            style="text-decoration:none"
        >
            <Card
                padding="lg"
                shadow="lg"
                styles=Styles::default().class("root", "image-card-card")
                radius="md"
            >
                <div
                    class="image-card-image"
                    style="background-image:url(assets/photo-1530122037265-a5f1f91d3b99.webp)"
                ></div>
                <div class="image-card-overlay"></div>
                <div class="image-card-content">
                    <div>
                        <Text
                            size="lg"
                            styles=Styles::default().class("root", "image-card-title")
                            weight="500"
                        >
                            "Journey to Swiss Alps"
                        </Text>
                        <Group justify="space-between" gap="xs">
                            <Text
                                size="sm"
                                styles=Styles::default().class("root", "image-card-author")
                            >
                                "Robert Gluesticker"
                            </Text>
                            <Group gap="lg">
                                <Center>
                                    <Icon
                                        icon=tb::TbEyeOutline
                                        width="16"
                                        height="16"
                                        style="stroke-width:1.5;color:var(--mantine-color-dark-2)"
                                    />
                                    <Text
                                        size="sm"
                                        styles=Styles::default()
                                            .class("root", "image-card-body-text")
                                    >
                                        "7847"
                                    </Text>
                                </Center>
                                <Center>
                                    <Icon
                                        icon=tb::TbMessageCircleOutline
                                        width="16"
                                        height="16"
                                        style="stroke-width:1.5;color:var(--mantine-color-dark-2)"
                                    />
                                    <Text
                                        size="sm"
                                        styles=Styles::default()
                                            .class("root", "image-card-body-text")
                                    >
                                        "5"
                                    </Text>
                                </Center>
                            </Group>
                        </Group>
                    </div>
                </div>
            </Card>
        </a>
    }
}
