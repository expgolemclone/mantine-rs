use leptos::prelude::*;
use mantine::*;

#[component]
pub fn SliderWhite() -> impl IntoView {
    view! {
        <Slider
            default_value=40.0
            thumb_label="Slider"
            styles=Styles::default()
                .class("thumb", "slider-white-thumb")
                .class("label", "slider-white-label")
        />
    }
}
