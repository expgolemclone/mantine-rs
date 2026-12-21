use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn AuthenticationForm() -> impl IntoView {
    let register = RwSignal::new(false);
    let submitted = RwSignal::new(false);
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let email_error = Signal::derive(move || {
        let input = email.get();
        let valid = input.split_once('@').is_some_and(|(a, b)| {
            !a.is_empty()
                && !b.is_empty()
                && !b.contains('@')
                && !input.contains(char::is_whitespace)
        });
        if submitted.get() && !valid {
            "Invalid email".to_owned()
        } else {
            String::new()
        }
    });
    let password_error = Signal::derive(move || {
        if submitted.get() && password.get().chars().count() < 6 {
            "Password should include at least 6 characters".to_owned()
        } else {
            String::new()
        }
    });
    view! {
        <Paper radius="md" padding="lg" with_border=true>
            <Text size="lg" weight="500" color="bright">
                "Welcome to Mantine, "
                {move || if register.get() { "register" } else { "login" }}
                " with"
            </Text>
            <Group
                grow=true
                styles=Styles::default().style("root", "margin-block:var(--mantine-spacing-md)")
            >
                <Button
                    radius="xl"
                    variant="default"
                    left_section=move || view! { <img src="assets/google.svg" width="14" alt="" /> }
                >
                    "Google"
                </Button>
                <Button
                    radius="xl"
                    variant="default"
                    left_section=move || {
                        view! {
                            <Icon
                                icon=tb::TbBrandTwitterFilled
                                width="16"
                                height="16"
                                style="stroke-width:1.5;color:#00acee"
                            />
                        }
                    }
                >
                    "Twitter"
                </Button>
            </Group>
            <Divider
                label="Or continue with email"
                label_position="center"
                styles=Styles::default()
                    .style("label", "color:var(--mantine-color-bright);opacity:.85")
                    .style("root", "margin-block:var(--mantine-spacing-lg)")
            />
            <form
                novalidate
                on:submit=move |ev| {
                    ev.prevent_default();
                    submitted.set(true);
                }
            >
                <Stack>
                    <Show when=move || register.get()>
                        <TextInput label="Name" placeholder="Your name" radius="md" />
                    </Show>
                    <TextInput
                        label="Email"
                        required=true
                        placeholder="hello@mantine.dev"
                        value=email
                        radius="md"
                        error=email_error
                    />
                    <PasswordInput
                        label="Password"
                        required=true
                        placeholder="Your password"
                        value=password
                        radius="md"
                        error=password_error
                    />
                    <Show when=move || register.get()>
                        <Checkbox label="I accept terms and conditions" default_checked=true />
                    </Show>
                </Stack>
                <Group
                    justify="space-between"
                    styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xl)")
                >
                    <UnstyledButton
                        styles=Styles::default()
                            .style(
                                "root",
                                "color:var(--mantine-color-bright);opacity:.85;font-size:var(--mantine-font-size-xs);line-height:var(--mantine-line-height-xs)",
                            )
                        on:click=move |_| {
                            register.update(|r| *r = !*r);
                            submitted.set(false);
                        }
                    >
                        {move || {
                            if register.get() {
                                "Already have an account? Login"
                            } else {
                                "Don't have an account? Register"
                            }
                        }}
                    </UnstyledButton>
                    <Button button_type="submit" radius="xl">
                        {move || if register.get() { "Register" } else { "Login" }}
                    </Button>
                </Group>
            </form>
        </Paper>
    }
}
