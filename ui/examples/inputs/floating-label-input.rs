use leptos::prelude::*;
use mantine::*;

#[component]
pub fn FloatingLabelInput() -> impl IntoView {
    view! {
        <TextInput
            label="Floating label"
            placeholder="OMG, it also has a placeholder"
            required=true
            autocomplete="off"
            styles=Styles::default()
                .class("root", "floating-label-input-root")
                .class("input", "floating-label-input-input")
                .class("label", "floating-label-input-label")
                .class("required", "floating-label-input-required")
                .style("root", "margin-top:var(--mantine-spacing-md)")
        />
    }
}
