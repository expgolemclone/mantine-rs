use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn ArticleCard() -> impl IntoView {
    let liked = RwSignal::new(true);
    let saved = RwSignal::new(true);
    let copied = RwSignal::new(false);
    let title = "Resident Evil Village review";
    view! {
        <Card
            with_border=true
            radius="md"
            styles=Styles::default().class("root", "article-card-card")
        >
            <CardSection>
                <a href="https://mantine.dev" target="_blank" rel="noreferrer">
                    <Image
                        src=String::from("assets/article.png")
                        height="180"
                        alt=title
                        styles=Styles::default().class("root", "article-card-image")
                    />
                </a>
            </CardSection>
            <Badge variant="gradient" styles=Styles::default()
                .class("root", "article-card-rating")
                .style(
                    "root",
                    "background:linear-gradient(145deg,var(--mantine-color-indigo-filled),var(--mantine-color-violet-filled))",
                )>"Outstanding"</Badge>
            <Anchor
                href="https://mantine.dev"
                styles=Styles::default().class("root", "article-card-title")
                attr:target="_blank"
                attr:rel="noreferrer"
            >
                {title}
            </Anchor>
            <Text font_size="sm" line_clamp=4 styles=Styles::default().style("root", "opacity:.9")>
                "Resident Evil Village is a direct sequel to 2017’s Resident Evil 7, but takes a very different direction to its predecessor, namely the fact that this time round instead of fighting against various mutated zombies, you’re now dealing with more occult enemies like werewolves and vampires."
            </Text>
            <Group
                justify="space-between"
                styles=Styles::default().class("root", "article-card-footer")
            >
                <Group gap="xs">
                    <Avatar src="assets/avatar-1.png" size="24" alt="Bill Wormeater" />
                    <Text font_size="sm">"Bill Wormeater"</Text>
                </Group>
                <Flex gap="8">
                    <ActionIcon
                        styles=Styles::default().class("root", "article-card-action")
                        attr:aria-label="Like"
                        attr:aria-pressed=move || liked.get().to_string()
                        on:click=move |_| liked.update(|a| *a = !*a)
                    >
                        <Icon
                            icon=Signal::derive(move || {
                                if liked.get() { tb::TbHeartFilled } else { tb::TbHeartOutline }
                            })
                            width="16"
                            height="16"
                            style="color:var(--mantine-color-red-6)"
                        />
                    </ActionIcon>
                    <ActionIcon
                        styles=Styles::default().class("root", "article-card-action")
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
                            width="16"
                            height="16"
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
                                width="16"
                                height="16"
                                style="stroke-width:1.5;color:var(--mantine-color-cyan-6)"
                            />
                        </CopyButton>
                    </Tooltip>
                </Flex>
            </Group>
        </Card>
    }
}
