use leptos::prelude::*;
use mantine::*;

#[component]
pub fn StatsRingCard() -> impl IntoView {
    let completed = 1887;
    let total = 2334;
    let percent = completed as f64 / total as f64 * 100.0;
    view! {
        <Card
            with_border=true
            padding="xl"
            radius="md"
            styles=Styles::default().class("root", "stats-ring-card-card")
        >
            <div class="stats-ring-card-inner">
                <div>
                    <Text font_size="xl" styles=Styles::default().class("root", "stats-ring-card-label")>
                        "Project tasks"
                    </Text>
                    <div>
                        <Text styles=Styles::default()
                            .class("root", "stats-ring-card-lead")
                            .style("root", "margin-top:30px")>{completed}</Text>
                        <Text font_size="xs" color="dimmed">
                            "Completed"
                        </Text>
                    </div>
                    <Group styles=Styles::default()
                        .style(
                            "root",
                            "margin-top:var(--mantine-spacing-lg)",
                        )>
                        {[(total - completed, "Remaining"), (76, "In progress")]
                            .into_iter()
                            .map(|(value, label)| {
                                view! {
                                    <div>
                                        <Text styles=Styles::default()
                                            .class("root", "stats-ring-card-label")>{value}</Text>
                                        <Text size="xs" color="dimmed">
                                            {label}
                                        </Text>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </Group>
                </div>
                <div class="stats-ring-card-ring">
                    <RingProgress
                        round_caps=true
                        thickness=6.0
                        size=150.0
                        sections=vec![RingSection::new(percent, "blue")]
                    >
                        <div style="text-align:center">
                            <Text
                                font_size="lg"
                                styles=Styles::default().class("root", "stats-ring-card-label")
                            >
                                {format!("{percent:.0}%")}
                            </Text>
                            <Text font_size="xs" color="dimmed">
                                "Completed"
                            </Text>
                        </div>
                    </RingProgress>
                </div>
            </div>
        </Card>
    }
}
