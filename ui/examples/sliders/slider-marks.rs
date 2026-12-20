use leptos::prelude::*;
use mantine::*;

#[component]
pub fn SliderMarks() -> impl IntoView {
    let marks = (0..=8)
        .map(|i| {
            let value = i as f64 * 12.5;
            let label = if i % 2 == 0 {
                value.to_string()
            } else {
                "◦".to_owned()
            };
            SliderMark::new(value, label)
        })
        .collect();
    view! {
        <RangeSlider
            default_value=[30.0, 60.0]
            marks=marks
            thumb_from_label="Start"
            thumb_to_label="End"
            styles=Styles::default()
                .class("mark", "slider-marks-mark")
                .class("thumb", "slider-marks-thumb")
                .style("root", "margin-block:var(--mantine-spacing-xl)")
        />
    }
}
