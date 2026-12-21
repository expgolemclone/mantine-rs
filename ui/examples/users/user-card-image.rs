use leptos::prelude::*;
use mantine::*;

#[component]
pub fn UserCardImage() -> impl IntoView {
    let following = RwSignal::new(false);
    let stats = [("34K", "Followers"), ("187", "Follows"), ("1.6K", "Posts")];
    view! {
        <Card
            with_border=true
            padding="xl"
            radius="md"
            styles=Styles::default().class("root", "user-card-image-card")
        >
            <CardSection>
                <Image
                    src=String::from("assets/photo-1488590528505-98d2b5aba04b.webp")
                    height="140"
                    alt=""
                />
            </CardSection>
            <Avatar
                src="assets/avatar-9.png"
                size="80"
                radius="80"
                styles=Styles::default()
                    .class("root", "user-card-image-avatar")
                    .style("root", "margin:-30px auto 0")
                alt="Bill Headbanger"
            />
            <Text
                font_size="lg"
                weight="500"
                styles=Styles::default()
                    .style("root", "text-align:center;margin-top:var(--mantine-spacing-sm)")
            >
                "Bill Headbanger"
            </Text>
            <Text
                font_size="sm"
                color="dimmed"
                styles=Styles::default().style("root", "text-align:center")
            >
                "Fullstack engineer"
            </Text>
            <Group
                justify="center"
                gap="30"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                {stats
                    .into_iter()
                    .map(|(value, label)| {
                        view! {
                            <div style="text-align:center">
                                <Text font_size="lg" weight="500">
                                    {value}
                                </Text>
                                <Text
                                    font_size="sm"
                                    color="dimmed"
                                    styles=Styles::default().style("root", "line-height:1")
                                >
                                    {label}
                                </Text>
                            </div>
                        }
                    })
                    .collect_view()}
            </Group>
            <Button
                full_width=true
                radius="md"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xl)")
                size="md"
                variant="default"
                attr:aria-pressed=move || following.get().to_string()
                on:click=move |_| following.update(|v| *v = !*v)
            >
                {move || if following.get() { "Following" } else { "Follow" }}
            </Button>
        </Card>
    }
}
