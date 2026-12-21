use leptos::prelude::*;
use mantine::*;

#[component]
pub fn SwitchesCard() -> impl IntoView {
    let notifications = [
        (
            "Messages",
            "Direct messages you have received from other users",
        ),
        (
            "Review requests",
            "Code review requests from your team members",
        ),
        ("Comments", "Daily digest with comments on your posts"),
        (
            "Recommendations",
            "Digest with best community posts from previous week",
        ),
    ];
    view! {
        <Card
            with_border=true
            radius="md"
            padding="xl"
            styles=Styles::default().class("root", "switches-card-card")
        >
            <Text
                font_size="lg"
                styles=Styles::default().class("root", "switches-card-title")
                weight="500"
            >
                "Configure notifications"
            </Text>
            <Text
                font_size="xs"
                color="dimmed"
                styles=Styles::default().style("root", "margin:3px 0 var(--mantine-spacing-xl)")
            >
                "Choose what notifications you want to receive"
            </Text>
            {notifications
                .into_iter()
                .map(|(title, description)| {
                    view! {
                        <Group
                            justify="space-between"
                            styles=Styles::default().class("root", "switches-card-item")
                            wrap="nowrap"
                            gap="xl"
                        >
                            <div>
                                <Text>{title}</Text>
                                <Text size="xs" color="dimmed">
                                    {description}
                                </Text>
                            </div>
                            <Switch
                                on_label="ON"
                                off_label="OFF"
                                styles=Styles::default().class("root", "switches-card-switch")
                                size="lg"
                                aria_label=title
                            />
                        </Group>
                    }
                })
                .collect_view()}
        </Card>
    }
}
