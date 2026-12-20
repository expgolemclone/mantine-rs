use leptos::prelude::*;
use mantine::*;

#[component]
pub fn AuthenticationImage() -> impl IntoView {
    view! {
        <div class="authentication-image-wrapper">
            <Paper styles=Styles::default().class("root", "authentication-image-form")>
                <Title order=2 styles=Styles::default().class("root", "authentication-image-title")>
                    "Welcome back to Mantine!"
                </Title>
                <TextInput
                    label="Email address"
                    placeholder="hello@gmail.com"
                    size="md"
                    radius="md"
                    autocomplete="email"
                />
                <PasswordInput
                    label="Password"
                    placeholder="Your password"
                    size="md"
                    radius="md"
                    autocomplete="current-password"
                    styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
                />
                <Checkbox
                    label="Keep me logged in"
                    size="md"
                    styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xl)")
                />
                <Button
                    full_width=true
                    size="md"
                    radius="md"
                    styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xl)")
                >
                    "Login"
                </Button>
                <Text styles=Styles::default()
                    .style(
                        "root",
                        "text-align:center;margin-top:var(--mantine-spacing-md)",
                    )>
                    "Don't have an account? "<Anchor href="#" weight="500">
                        "Register"
                    </Anchor>
                </Text>
            </Paper>
        </div>
    }
}
