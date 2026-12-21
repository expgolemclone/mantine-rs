use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn BadgeCard() -> impl IntoView {
    let liked = RwSignal::new(false);
    let badges = [
        ("☀️", "Sunny weather"),
        ("🦓", "Onsite zoo"),
        ("🌊", "Sea"),
        ("🌲", "Nature"),
        ("🤽", "Water sports"),
    ];
    view! {
        <Card
            with_border=true
            radius="md"
            padding="md"
            styles=Styles::default().class("root", "badge-card-card")
        >
            <CardSection>
                <Image
                    src=String::from("assets/photo-1437719417032-8595fd9e9dc6.webp")
                    alt="Verudela Beach"
                    height="180"
                />
            </CardSection>
            <CardSection attr:style="margin-top:var(--mantine-spacing-md)">
                <Group justify="space-between">
                    <Text font_size="lg" weight="500">
                        "Verudela Beach"
                    </Text>
                    <Badge size="sm" variant="light">
                        "Croatia"
                    </Badge>
                </Group>
                <Text
                    font_size="sm"
                    styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xs)")
                >
                    "Completely renovated for the season 2020, Arena Verudela Beach Apartments are fully equipped and modernly furnished 4-star self-service apartments located on the Adriatic coastline by one of the most beautiful beaches in Pula."
                </Text>
            </CardSection>
            <CardSection>
                <Text
                    styles=Styles::default()
                        .class("root", "badge-card-label")
                        .style("root", "margin-top:var(--mantine-spacing-md)")
                    color="dimmed"
                >
                    "Perfect for you, if you enjoy"
                </Text>
                <Group gap="7" styles=Styles::default().style("root", "margin-top:5px")>
                    {badges
                        .into_iter()
                        .map(|(emoji, label)| {
                            view! {
                                <Badge variant="light" left_section=move || emoji>
                                    {label}
                                </Badge>
                            }
                        })
                        .collect_view()}
                </Group>
            </CardSection>
            <Flex
                gap="md"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xs)")
            >
                <Button radius="md" styles=Styles::default().style("root", "flex:1")>
                    "Show details"
                </Button>
                <ActionIcon
                    variant="default"
                    radius="md"
                    size="36"
                    attr:aria-label="Like"
                    attr:aria-pressed=move || liked.get().to_string()
                    on:click=move |_| liked.update(|x| *x = !*x)
                >
                    <span class="badge-card-like">
                        <Icon
                            width="20"
                            height="20"
                            style="stroke-width:1.5"
                            icon=Signal::derive(move || {
                                if liked.get() { tb::TbHeartFilled } else { tb::TbHeartOutline }
                            })
                        />
                    </span>
                </ActionIcon>
            </Flex>
        </Card>
    }
}
