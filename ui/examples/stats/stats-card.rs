use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn StatsCard() -> impl IntoView {
    view! {
        <Paper
            radius="md"
            with_border=true
            styles=Styles::default()
                .class("root", "stats-card-card")
                .style("root", "margin-top:20px")
        >
            <ThemeIcon
                styles=Styles::default().class("root", "stats-card-icon")
                size="60"
                radius="60"
            >
                <Icon icon=tb::TbSwimmingOutline width="32" height="32" style="stroke-width:1.5;" />
            </ThemeIcon>
            <Text
                weight="700"
                styles=Styles::default()
                    .class("root", "stats-card-title")
                    .style("root", "text-align:center")
            >
                "Swimming challenge"
            </Text>
            <Text
                color="dimmed"
                font_size="sm"
                styles=Styles::default().style("root", "text-align:center")
            >
                "32 km / week"
            </Text>
            <Group
                justify="space-between"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xs)")
            >
                <Text font_size="sm" color="dimmed">
                    "Progress"
                </Text>
                <Text font_size="sm" color="dimmed">
                    "62%"
                </Text>
            </Group>
            <Progress
                value=62.0
                styles=Styles::default().style("root", "margin-top:5px")
                aria_label="Progress"
            />
            <Group
                justify="space-between"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                <Text font_size="sm">"20 / 36 km"</Text>
                <Badge size="sm">"4 days left"</Badge>
            </Group>
        </Paper>
    }
}
