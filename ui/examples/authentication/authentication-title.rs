use leptos::prelude::*;
use mantine::*;

#[component]
pub fn AuthenticationTitle() -> impl IntoView {
    view! {
        <Container size="420" styles=Styles::default().style("root", "margin-block:40px")>
            <Title styles=Styles::default()
                .class("root", "authentication-title-title")
                .style("root", "text-align:center")>"Welcome back!"</Title>
            <Text styles=Styles::default()
                .class(
                    "root",
                    "authentication-title-subtitle",
                )>"Do not have an account yet? "<Anchor href="#">"Create account"</Anchor></Text>
            <Paper
                with_border=true
                shadow="sm"
                padding="22"
                radius="md"
                styles=Styles::default().style("root", "margin-top:30px")
            >
                <TextInput
                    label="Email"
                    placeholder="you@mantine.dev"
                    required=true
                    radius="md"
                    autocomplete="email"
                />
                <PasswordInput
                    label="Password"
                    placeholder="Your password"
                    required=true
                    radius="md"
                    autocomplete="current-password"
                    styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
                />
                <Group
                    justify="space-between"
                    styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-lg)")
                >
                    <Checkbox label="Remember me" />
                    <Anchor href="#" size="sm">
                        "Forgot password?"
                    </Anchor>
                </Group>
                <Button
                    full_width=true
                    radius="md"
                    styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xl)")
                >
                    "Sign in"
                </Button>
            </Paper>
        </Container>
    }
}
