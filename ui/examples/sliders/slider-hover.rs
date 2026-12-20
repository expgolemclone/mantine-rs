use leptos::prelude::*;
use mantine::*;

#[component]
pub fn SliderHover() -> impl IntoView {
    view! {
        <Slider
            default_value=40.0
            min=10.0
            max=90.0
            thumb_label="Hover slider"
            styles=Styles::default()
                .class("thumb", "slider-hover-thumb")
                .class("label", "slider-hover-label")
                .class("root", "slider-hover-slider")
        />
    }
}
