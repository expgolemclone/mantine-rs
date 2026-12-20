use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn StatsRing() -> impl IntoView {
    let data = [
        (
            "Page views",
            "456,578",
            65.0,
            "teal",
            tb::TbArrowUpRightOutline,
        ),
        (
            "New users",
            "2,550",
            72.0,
            "blue",
            tb::TbArrowUpRightOutline,
        ),
        ("Orders", "4,735", 52.0, "red", tb::TbArrowDownRightOutline),
    ];
    view! {
        <SimpleGrid breakpoints=vec![
            (768, 3),
        ]>
            {data
                .into_iter()
                .map(|(label, count, progress, color, icon)| {
                    view! {
                        <Paper with_border=true radius="md" padding="xs">
                            <Group>
                                <RingProgress
                                    size=80.0
                                    round_caps=true
                                    thickness=8.0
                                    sections=vec![RingSection::new(progress, color)]
                                >
                                    <Center>
                                        <Icon
                                            icon=icon
                                            width="20"
                                            height="20"
                                            style="stroke-width:1.5"
                                        />
                                    </Center>
                                </RingProgress>
                                <div>
                                    <Text
                                        color="dimmed"
                                        size="xs"
                                        weight="700"
                                        styles=Styles::default()
                                            .style("root", "text-transform:uppercase")
                                    >
                                        {label}
                                    </Text>
                                    <Text weight="700" size="xl">
                                        {count}
                                    </Text>
                                </div>
                            </Group>
                        </Paper>
                    }
                })
                .collect_view()}
        </SimpleGrid>
    }
}
