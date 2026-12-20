use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ArticleCardVertical() -> impl IntoView {
    let title = "The best laptop for Frontend engineers in 2022";
    view! {
        <Card
            with_border=true
            radius="md"
            padding="0"
            styles=Styles::default().class("root", "article-card-vertical-card")
        >
            <Image
                src=String::from("assets/photo-1602080858428-57174f9431cf.webp")
                styles=Styles::default().class("root", "article-card-vertical-image")
                alt=title
            />
            <div class="article-card-vertical-body">
                <Text
                    weight="700"
                    size="xs"
                    styles=Styles::default().style("root", "text-transform:uppercase;opacity:.8")
                >
                    "Technology"
                </Text>
                <Text styles=Styles::default()
                    .class("root", "article-card-vertical-title")
                    .style(
                        "root",
                        "margin:var(--mantine-spacing-xs) 0 var(--mantine-spacing-md)",
                    )>{title}</Text>
                <Group gap="xs">
                    <Group gap="7">
                        <Avatar size="20" src="assets/avatar-8.png" alt="Elsa Typechecker" />
                        <Text size="xs" color="bright">
                            "Elsa Typechecker"
                        </Text>
                    </Group>
                    <Text span=true size="xs" styles=Styles::default().style("root", "opacity:.8")>
                        "•"
                    </Text>
                    <Text size="xs" styles=Styles::default().style("root", "opacity:.8")>
                        "Feb 6th"
                    </Text>
                </Group>
            </div>
        </Card>
    }
}
