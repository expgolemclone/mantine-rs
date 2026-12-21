use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ForgotPasswordInput() -> impl IntoView {
    view! {
        <Group justify="space-between" styles=Styles::default().style("root", "margin-bottom:5px")>
            <label for="your-password" style="display:flex">
                <Text span=true size="sm" weight="500">
                    "Your password"
                </Text>
            </label>
            <Anchor
                href="#"
                weight="500"
                font_size="xs"
                styles=Styles::default().style("root", "padding-top:2px")
                on:click=move |event| event.prevent_default()
            >
                "Forgot your password?"
            </Anchor>
        </Group>
        <PasswordInput placeholder="Your password" id="your-password" />
    }
}
