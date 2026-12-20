use leptos::prelude::*;
use mantine::*;

#[component]
pub fn SliderLabel() -> impl IntoView {
    view! {
        <RangeSlider
            label_always_on=true
            default_value=[20.0, 60.0]
            thumb_from_label="Start value"
            thumb_to_label="End value"
            styles=Styles::default()
                .class("thumb", "slider-label-thumb")
                .class("label", "slider-label-label")
        />
    }
}
