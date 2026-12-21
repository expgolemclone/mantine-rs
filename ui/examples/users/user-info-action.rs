use leptos::prelude::*;
use mantine::*;

#[component]
pub fn UserInfoAction() -> impl IntoView {
    view! {
        <Paper
            radius="md"
            with_border=true
            padding="lg"
            styles=Styles::default()
                .style("root", "background:var(--mantine-color-body);text-align:center")
        >
            <Avatar
                src="assets/avatar-8.png"
                size="120"
                radius="120"
                styles=Styles::default().style("root", "margin-inline:auto")
                alt="Jane Fingerlicker"
            />
            <Text
                font_size="lg"
                weight="500"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                "Jane Fingerlicker"
            </Text>
            <Text color="dimmed" font_size="sm">
                "jfingerlicker@me.io • Art director"
            </Text>
            <Button
                variant="default"
                full_width=true
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                "Send message"
            </Button>
        </Paper>
    }
}
