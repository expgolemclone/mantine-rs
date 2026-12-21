use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn StatsGridIcons() -> impl IntoView {
    let data = [
        ("Revenue", "$13,456", 34),
        ("Profit", "$4,145", -13),
        ("Coupons usage", "745", 18),
    ];
    view! {
        <div class="stats-grid-icons-root">
            <SimpleGrid breakpoints=vec![
                (768, 3),
            ]>
                {data
                    .into_iter()
                    .map(|(title, value, diff)| {
                        let (arrow, color) = if diff > 0 {
                            (
                                tb::TbArrowUpRightOutline,
                                "light-dark(var(--mantine-color-teal-9), var(--mantine-color-teal-text))",
                            )
                        } else {
                            (
                                tb::TbArrowDownRightOutline,
                                "light-dark(var(--mantine-color-red-9), var(--mantine-color-red-text))",
                            )
                        };
                        view! {
                            <Paper with_border=true padding="md" radius="md">
                                <Group justify="space-between">
                                    <div>
                                        <Text
                                            color="dimmed"
                                            weight="700"
                                            font_size="xs"
                                            styles=Styles::default()
                                                .class("root", "stats-grid-icons-label")
                                                .style("root", "text-transform:uppercase")
                                        >
                                            {title}
                                        </Text>
                                        <Text weight="700" font_size="xl">
                                            {value}
                                        </Text>
                                    </div>
                                    <ThemeIcon color="gray" variant="light" size="38" radius="md">
                                        <Icon
                                            icon=arrow
                                            width="28"
                                            height="28"
                                            style=format!("stroke-width:1.5;color:{color}")
                                        />
                                    </ThemeIcon>
                                </Group>
                                <Text
                                    color="dimmed"
                                    font_size="sm"
                                    styles=Styles::default()
                                        .style("root", "margin-top:var(--mantine-spacing-md)")
                                >
                                    <Text span=true color=color weight="700">
                                        {diff}
                                        "%"
                                    </Text>
                                    {if diff > 0 { " increase" } else { " decrease" }}
                                    " compared to last month"
                                </Text>
                            </Paper>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </div>
    }
}
