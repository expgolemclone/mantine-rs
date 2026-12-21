use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ProgressCardColored() -> impl IntoView {
    view! {
        <Card
            with_border=true
            radius="md"
            padding="xl"
            styles=Styles::default().class("root", "progress-card-colored-card")
        >
            <Text
                font_size="xs"
                weight="700"
                styles=Styles::default()
                    .class("root", "progress-card-colored-title")
                    .style("root", "text-transform:uppercase")
            >
                "Monthly goal"
            </Text>
            <Text
                font_size="lg"
                weight="500"
                styles=Styles::default().class("root", "progress-card-colored-stats")
            >
                "$5.431 / $10.000"
            </Text>
            <Progress
                value=54.31
                size="lg"
                radius="xl"
                styles=Styles::default()
                    .class("root", "progress-card-colored-progress-track")
                    .class("section", "progress-card-colored-progress-section")
                    .style("root", "margin-top:var(--mantine-spacing-md)")
                aria_label="Monthly goal progress"
            />
        </Card>
    }
}
