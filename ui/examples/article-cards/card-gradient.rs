use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn CardGradient() -> impl IntoView {
    view! {
        <Paper
            with_border=true
            radius="md"
            styles=Styles::default().class("root", "card-gradient-card")
        >
            <ThemeIcon
                variant="gradient"
                size="xl"
                radius="md"
                styles=Styles::default()
                    .style(
                        "root",
                        "background-image:linear-gradient(0deg,var(--mantine-color-pink-filled),var(--mantine-color-orange-filled))",
                    )
            >
                <Icon
                    icon=tb::TbColorSwatchOutline
                    width="28"
                    height="28"
                    style="stroke-width:1.5;"
                />
            </ThemeIcon>
            <Text
                size="xl"
                weight="500"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                "Theming documentation"
            </Text>
            <Text
                size="sm"
                color="dimmed"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-sm)")
            >
                "Extend the default theme with additional colors, replace shadows, radius, spacing, fonts and many other properties to match your design requirements. You can access the Mantine theme in any part of your application via context and use it to build your own components."
            </Text>
        </Paper>
    }
}
