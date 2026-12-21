use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn StatsSegments() -> impl IntoView {
    let devices = [
        ("Mobile", "204,001", 59.0, "light-dark(#087f5b, #47d6ab)"),
        ("Desktop", "121,017", 35.0, "light-dark(#03141a, #dce5e8)"),
        ("Tablet", "31,118", 6.0, "light-dark(#0b7285, #4fcdf7)"),
    ];
    view! {
        <Paper with_border=true padding="md" radius="md">
            <Group justify="space-between">
                <Group align="flex-end" gap="xs">
                    <Text font_size="xl" weight="700">
                        "345,765"
                    </Text>
                    <Text
                        color="light-dark(var(--mantine-color-teal-9), var(--mantine-color-teal-text))"
                        styles=Styles::default().class("root", "stats-segments-diff")
                        font_size="sm"
                        weight="700"
                    >
                        <span>"18%"</span>
                        <Icon
                            icon=tb::TbArrowUpRightOutline
                            width="16"
                            height="16"
                            style="stroke-width:1.5;margin-bottom:4px"
                        />
                    </Text>
                </Group>
                <span class="stats-segments-icon">
                    <Icon
                        icon=tb::TbDeviceAnalyticsOutline
                        width="22"
                        height="22"
                        style="stroke-width:1.5;"
                    />
                </span>
            </Group>
            <Text color="dimmed" font_size="sm">
                "Page views compared to previous month"
            </Text>
            <ProgressRoot
                size="34"
                styles=Styles::default()
                    .class("root", "stats-segments-devices")
                    .style("root", "margin-top:40px")
            >
                {devices
                    .into_iter()
                    .map(|(label, _, part, color)| {
                        view! {
                            <ProgressSection value=part color=color aria_label=label>
                                {(part > 10.0)
                                    .then(|| {
                                        view! { <ProgressLabel>{part}"%"</ProgressLabel> }
                                    })}
                            </ProgressSection>
                        }
                    })
                    .collect_view()}
            </ProgressRoot>
            <SimpleGrid
                breakpoints=vec![(576, 3)]
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xl)")
            >
                {devices
                    .into_iter()
                    .map(|(label, count, part, color)| {
                        view! {
                            <div class="stats-segments-stat" style:border-bottom-color=color>
                                <Text
                                    font_size="xs"
                                    color="dimmed"
                                    weight="700"
                                    styles=Styles::default()
                                        .style("root", "text-transform:uppercase")
                                >
                                    {label}
                                </Text>
                                <Group justify="space-between" align="flex-end" gap="0">
                                    <Text weight="700">{count}</Text>
                                    <Text
                                        color=color
                                        weight="700"
                                        size="sm"
                                        styles=Styles::default()
                                            .class("root", "stats-segments-stat-count")
                                    >
                                        {part}
                                        "%"
                                    </Text>
                                </Group>
                            </div>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </Paper>
    }
}
