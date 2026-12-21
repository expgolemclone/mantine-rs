use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn StatsGrid() -> impl IntoView {
    let data = [
        ("Revenue", tb::TbReceipt2Outline, "13,456", 34),
        ("Profit", tb::TbCoinOutline, "4,145", -13),
        ("Coupons usage", tb::TbDiscountOutline, "745", 18),
        ("New customers", tb::TbUserPlusOutline, "188", -30),
    ];
    view! {
        <div class="stats-grid-root">
            <SimpleGrid breakpoints=vec![
                (576, 2),
                (992, 4),
            ]>
                {data
                    .into_iter()
                    .map(|(title, icon, value, diff)| {
                        let (arrow, color) = if diff > 0 {
                            (tb::TbArrowUpRightOutline, "teal")
                        } else {
                            (tb::TbArrowDownRightOutline, "red")
                        };
                        view! {
                            <Paper with_border=true padding="md" radius="md">
                                <Group justify="space-between">
                                    <Text
                                        size="xs"
                                        color="dimmed"
                                        styles=Styles::default().class("root", "stats-grid-title")
                                    >
                                        {title}
                                    </Text>
                                    <span class="stats-grid-icon">
                                        <Icon
                                            icon=icon
                                            width="22"
                                            height="22"
                                            style="stroke-width:1.5"
                                        />
                                    </span>
                                </Group>
                                <Group
                                    align="flex-end"
                                    gap="xs"
                                    styles=Styles::default().style("root", "margin-top:25px")
                                >
                                    <Text styles=Styles::default()
                                        .class("root", "stats-grid-value")>{value}</Text>
                                    <Text
                                        color=format!(
                                            "light-dark(var(--mantine-color-{color}-9), var(--mantine-color-{color}-text))",
                                        )
                                        size="sm"
                                        weight="500"
                                        styles=Styles::default().class("root", "stats-grid-diff")
                                    >
                                        <span>{diff}"%"</span>
                                        <Icon
                                            icon=arrow
                                            width="16"
                                            height="16"
                                            style="stroke-width:1.5"
                                        />
                                    </Text>
                                </Group>
                                <Text
                                    font_size="xs"
                                    color="dimmed"
                                    styles=Styles::default().style("root", "margin-top:7px")
                                >
                                    "Compared to previous month"
                                </Text>
                            </Paper>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </div>
    }
}
