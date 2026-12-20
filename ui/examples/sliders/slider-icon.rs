use leptos::prelude::*;
use mantine::*;

#[component]
pub fn SliderIcon() -> impl IntoView {
    let styles = Styles::default()
        .class("thumb", "slider-icon-thumb")
        .class("label", "slider-icon-label");
    view! {
        <Slider
            color="red"
            default_value=40.0
            thumb_label="Slider with heart icon"
            styles=styles.clone()
        />
        <RangeSlider
            color="red"
            default_value=[20.0, 60.0]
            thumb_from_label="Minimum range slider"
            thumb_to_label="Maximum range slider"
            styles=styles.style("root", "margin-top:var(--mantine-spacing-xl)")
        />
    }
}
