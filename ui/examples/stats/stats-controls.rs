use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn StatsControls() -> impl IntoView {
    let sports = [
        (tb::TbRunOutline, "Running", 8),
        (tb::TbSwimmingOutline, "Swimming", 5),
        (tb::TbBikeOutline, "Bike", 6),
    ];
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let day = RwSignal::new(24i32);
    let date = move || js_sys::Date::new_with_year_month_day(2021, 9, day.get());
    view! {
        <div class="stats-controls-root">
            <div class="stats-controls-controls">
                <UnstyledButton
                    styles=Styles::default().class("root", "stats-controls-control")
                    on:click=move |_| day.update(|d| *d += 1)
                    attr:aria-label="Next day"
                >
                    <span class="stats-controls-control-icon">
                        <Icon
                            icon=tb::TbChevronUpOutline
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    </span>
                </UnstyledButton>
                <div class="stats-controls-date">
                    <Text styles=Styles::default()
                        .class(
                            "root",
                            "stats-controls-day",
                        )>{move || format!("{:02}", date().get_date())}</Text>
                    <Text styles=Styles::default()
                        .class(
                            "root",
                            "stats-controls-month",
                        )>{move || months[date().get_month() as usize]}</Text>
                </div>
                <UnstyledButton
                    styles=Styles::default().class("root", "stats-controls-control")
                    on:click=move |_| day.update(|d| *d -= 1)
                    attr:aria-label="Previous day"
                >
                    <span class="stats-controls-control-icon">
                        <Icon
                            icon=tb::TbChevronDownOutline
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    </span>
                </UnstyledButton>
            </div>
            <Group styles=Styles::default()
                .style(
                    "root",
                    "flex:1",
                )>
                {sports
                    .into_iter()
                    .map(|(icon, label, distance)| {
                        view! {
                            <Paper
                                styles=Styles::default().class("root", "stats-controls-stat")
                                radius="md"
                                shadow="md"
                                padding="xs"
                            >
                                <span class="stats-controls-icon">
                                    <Icon
                                        icon=icon
                                        width="32"
                                        height="32"
                                        style="stroke-width:1.5"
                                    />
                                </span>
                                <div>
                                    <Text styles=Styles::default()
                                        .class("root", "stats-controls-label")>{label}</Text>
                                    <Text
                                        font_size="xs"
                                        styles=Styles::default()
                                            .class("root", "stats-controls-count")
                                    >
                                        <span class="stats-controls-value">{distance}"km"</span>
                                        " / 10km"
                                    </Text>
                                </div>
                            </Paper>
                        }
                    })
                    .collect_view()}
            </Group>
        </div>
    }
}
