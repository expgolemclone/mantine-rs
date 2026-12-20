use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ContainedInputs() -> impl IntoView {
    let styles = Styles::default()
        .class("root", "contained-inputs-root")
        .class("input", "contained-inputs-input")
        .class("label", "contained-inputs-label");
    view! {
        <TextInput label="Shipping address" placeholder="15329 Huston 21st" styles=styles.clone() />
        <Select
            data=choices(["Leptos", "Angular", "Svelte", "Vue"])
            placeholder="Pick one"
            label="Your favorite library/framework"
            styles=styles.style("root", "margin-top:var(--mantine-spacing-md)")
        />
    }
}
