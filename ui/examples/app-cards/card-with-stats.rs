use leptos::prelude::*;
use mantine::*;

#[component]
pub fn CardWithStats() -> impl IntoView {
    let stats = [
        ("Distance", "27.4 km"),
        ("Avg. speed", "9.6 km/h"),
        ("Score", "88/100"),
    ];
    view! {
        <Card
            with_border=true
            padding="lg"
            radius="md"
            styles=Styles::default().class("root", "card-with-stats-card")
        >
            <CardSection>
                <Image
                    src=String::from("assets/photo-1581889470536-467bdbe30cd0.webp")
                    alt="Running challenge"
                    height="100"
                />
            </CardSection>
            <Group
                justify="space-between"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-lg)")
            >
                <Text styles=Styles::default()
                    .class("root", "card-with-stats-title")>"Running challenge"</Text>
                <Group gap="5">
                    <Text font_size="xs" color="dimmed">
                        "80% completed"
                    </Text>
                    <RingProgress
                        size=18.0
                        thickness=2.0
                        sections=vec![RingSection::new(80.0, "blue")]
                    />
                </Group>
            </Group>
            <Text
                color="dimmed"
                font_size="xs"
                styles=Styles::default()
                    .style("root", "margin:var(--mantine-spacing-sm) 0 var(--mantine-spacing-md)")
            >
                "56 km this month • 17% improvement compared to last month • 443 place in global scoreboard"
            </Text>
            <CardSection>
                {stats
                    .into_iter()
                    .map(|(label, value)| {
                        view! {
                            <div>
                                <Text size="xs" color="dimmed">
                                    {label}
                                </Text>
                                <Text weight="500" size="sm">
                                    {value}
                                </Text>
                            </div>
                        }
                    })
                    .collect_view()}
            </CardSection>
        </Card>
    }
}
