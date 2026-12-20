use leptos::prelude::*;
use mantine::*;

#[component]
pub fn SliderInput() -> impl IntoView {
    let number = RwSignal::new(Some(2200.0));
    let value = RwSignal::new(2200.0);
    view! {
        <div class="slider-input-wrapper">
            <NumberInput
                value=number
                on_change=Callback::new(move |n: Option<f64>| value.set(n.unwrap_or(0.0)))
                label="Your daily kcal consumption"
                placeholder="2200 is an average value"
                step=50.0
                min=0.0
                max=8000.0
                hide_controls=true
                styles=Styles::default()
                    .class("input", "slider-input-input")
                    .class("label", "slider-input-label")
            />
            <Slider
                max=8000.0
                step=50.0
                min=0.0
                value=value
                on_change=Callback::new(move |n| number.set(Some(n)))
                size="2"
                thumb_label="Daily kcal"
                styles=Styles::default()
                    .class("root", "slider-input-slider")
                    .class("track", "slider-input-track")
                    .class("bar", "slider-input-bar")
                    .class("thumb", "slider-input-thumb")
                    .class("label", "slider-input-tooltip")
            />
        </div>
    }
}
