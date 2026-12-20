use leptos::prelude::*;
use mantine::*;

#[component]
pub fn GradientSegmentedControl() -> impl IntoView {
    view! {
        <SegmentedControl
            radius="xl"
            size="md"
            data=choices(["All", "AI/ML", "C++", "Rust", "TypeScript"])
            styles=Styles::default()
                .class("root", "gradient-segmented-control-root")
                .class("indicator", "gradient-segmented-control-indicator")
                .class("control", "gradient-segmented-control-control")
                .class("label", "gradient-segmented-control-label")
        />
    }
}
