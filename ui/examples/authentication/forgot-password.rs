use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn ForgotPassword() -> impl IntoView {
    view! {
        <Container size="460" styles=Styles::default().style("root", "margin-block:30px")>
            <Title styles=Styles::default()
                .class("root", "forgot-password-title")
                .style("root", "text-align:center")>"Forgot your password?"</Title>
            <Text
                color="dimmed"
                font_size="sm"
                styles=Styles::default().style("root", "text-align:center")
            >
                "Enter your email to get a reset link"
            </Text>
            <Paper
                with_border=true
                shadow="md"
                padding="30"
                radius="md"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xl)")
            >
                <TextInput label="Your email" placeholder="me@mantine.dev" required=true />
                <Group
                    justify="space-between"
                    styles=Styles::default()
                        .class("root", "forgot-password-controls")
                        .style("root", "margin-top:var(--mantine-spacing-lg)")
                >
                    <Anchor
                        href="#"
                        color="dimmed"
                        size="sm"
                        styles=Styles::default().class("root", "forgot-password-control")
                    >
                        <Center inline=true>
                            <Icon
                                icon=tb::TbArrowLeftOutline
                                width="12"
                                height="12"
                                style="stroke-width:1.5;"
                            />
                            <span style="margin-left:5px">"Back to the login page"</span>
                        </Center>
                    </Anchor>
                    <Button styles=Styles::default()
                        .class("root", "forgot-password-control")>"Reset password"</Button>
                </Group>
            </Paper>
        </Container>
    }
}
