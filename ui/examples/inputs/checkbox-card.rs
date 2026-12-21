use leptos::prelude::*;
use mantine::*;

#[component]
pub fn CheckboxCard() -> impl IntoView {
    view! {
        <label class="checkbox-card-button">
            <Checkbox
                default_checked=true
                size="md"
                aria_label="Mantine core"
                styles=Styles::default()
                    .style("root", "margin-right:var(--mantine-spacing-xl)")
                    .style("input", "cursor:pointer")
            />
            <div>
                <Text
                    weight="500"
                    styles=Styles::default().style("root", "margin-bottom:7px;line-height:1")
                >
                    "mantine"
                </Text>
                <Text font_size="sm" color="dimmed">
                    "Core components library: inputs, buttons, overlays, etc."
                </Text>
            </div>
        </label>
    }
}
