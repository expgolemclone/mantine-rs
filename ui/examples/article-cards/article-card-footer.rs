use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn ArticleCardFooter() -> impl IntoView {
    let liked = RwSignal::new(true);
    let saved = RwSignal::new(true);
    let copied = RwSignal::new(false);
    let title = "Top 50 underrated plants for house decoration";
    view! {
        <Card
            with_border=true
            padding="lg"
            radius="md"
            styles=Styles::default().class("root", "article-card-footer-card")
        >
            <CardSection attr:style="margin-bottom:var(--mantine-spacing-lg)">
                <Image
                    src=String::from("assets/photo-1483794344563-d27a8d18014e.webp")
                    alt=title
                    height="180"
                />
            </CardSection>
            <Badge color="violet" variant="outline">
                "Decorations"
            </Badge>
            <Text styles=Styles::default().class("root", "article-card-footer-title")>{title}</Text>
            <Group styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-lg)")>
                <Avatar src="assets/avatar-7.png" radius="sm" alt="Elsa Gardenowl" />
                <div>
                    <Text color="bright" weight="500">
                        "Elsa Gardenowl"
                    </Text>
                    <Text size="xs">"posted 34 minutes ago"</Text>
                </div>
            </Group>
            <CardSection>
                <Group justify="space-between">
                    <Text size="xs">
                        {move || {
                            if liked.get() {
                                "733 people liked this"
                            } else {
                                "732 people liked this"
                            }
                        }}
                    </Text>
                    <Flex gap="0">
                        <ActionIcon
                            variant="subtle"
                            color="gray"
                            attr:aria-label="Like"
                            attr:aria-pressed=move || liked.get().to_string()
                            on:click=move |_| liked.update(|a| *a = !*a)
                        >
                            <Icon
                                icon=Signal::derive(move || {
                                    if liked.get() { tb::TbHeartFilled } else { tb::TbHeartOutline }
                                })
                                width="20"
                                height="20"
                                style="color:var(--mantine-color-red-6)"
                            />
                        </ActionIcon>
                        <ActionIcon
                            variant="subtle"
                            color="gray"
                            attr:aria-label="Bookmark"
                            attr:aria-pressed=move || saved.get().to_string()
                            on:click=move |_| saved.update(|a| *a = !*a)
                        >
                            <Icon
                                icon=Signal::derive(move || {
                                    if saved.get() {
                                        tb::TbBookmarkFilled
                                    } else {
                                        tb::TbBookmarkOutline
                                    }
                                })
                                width="20"
                                height="20"
                                style="color:var(--mantine-color-yellow-7)"
                            />
                        </ActionIcon>
                        <Tooltip label=Signal::derive(move || {
                            if copied.get() { "Link copied" } else { "Copy link" }.to_owned()
                        })>
                            <CopyButton
                                value=String::from("https://mantine.dev")
                                copied=copied
                                styles=Styles::default()
                                    .style(
                                        "root",
                                        "background:transparent;padding:0;width:28px;height:28px",
                                    )
                                attr:aria-label="Share"
                            >
                                <Icon
                                    icon=tb::TbShare2Outline
                                    width="20"
                                    height="20"
                                    style="stroke-width:1.5;color:var(--mantine-color-cyan-6)"
                                />
                            </CopyButton>
                        </Tooltip>
                    </Flex>
                </Group>
            </CardSection>
        </Card>
    }
}
