use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ProgressCard() -> impl IntoView {
    view! {
        <Card
            with_border=true
            radius="md"
            padding="xl"
            styles=Styles::default().style("root", "background:var(--mantine-color-body)")
        >
            <Text
                font_size="xs"
                weight="700"
                color="dimmed"
                styles=Styles::default().style("root", "text-transform:uppercase")
            >
                "Monthly goal"
            </Text>
            <Text font_size="lg" weight="500">
                "$5.431 / $10.000"
            </Text>
            <Progress
                value=54.31
                size="lg"
                radius="xl"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
                aria_label="Monthly goal progress"
            />
        </Card>
    }
}
