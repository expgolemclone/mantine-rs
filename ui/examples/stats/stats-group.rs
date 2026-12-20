use leptos::prelude::*;
use mantine::*;

#[component]
pub fn StatsGroup() -> impl IntoView {
    let data = [
        (
            "Page views",
            "456,133",
            "24% more than in the same month last year, 33% more than two years ago",
        ),
        (
            "New users",
            "2,175",
            "13% less compared to last month, new user engagement up by 6%",
        ),
        (
            "Completed orders",
            "1,994",
            "1994 orders were completed this month, 97% satisfaction rate",
        ),
    ];
    view! {
        <div class="stats-group-root">
            {data
                .into_iter()
                .map(|(title, count, description)| {
                    view! {
                        <div class="stats-group-stat">
                            <Text styles=Styles::default()
                                .class("root", "stats-group-count")>{count}</Text>
                            <Text styles=Styles::default()
                                .class("root", "stats-group-title")>{title}</Text>
                            <Text styles=Styles::default()
                                .class("root", "stats-group-description")>{description}</Text>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
