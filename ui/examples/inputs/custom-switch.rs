use leptos::prelude::*;
use mantine::*;

#[component]
pub fn CustomSwitch() -> impl IntoView {
    view! {
        <Center styles=Styles::default().style("root", "padding:var(--mantine-spacing-md)")>
            <Switch
                label="Custom Switch"
                styles=Styles::default()
                    .class("body", "custom-switch-body")
                    .class("track", "custom-switch-track")
                    .class("thumb", "custom-switch-thumb")
            />
        </Center>
    }
}
