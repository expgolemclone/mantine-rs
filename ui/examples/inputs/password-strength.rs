use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn PasswordStrength() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let requirements = [
        "Has at least 6 characters",
        "Includes number",
        "Includes lowercase letter",
        "Includes uppercase letter",
        "Includes special symbol",
    ];
    let checks = Memo::new(move |_| {
        value.with(|s| {
            [
                s.chars().count() >= 6,
                s.chars().any(|c| c.is_ascii_digit()),
                s.chars().any(|c| c.is_ascii_lowercase()),
                s.chars().any(|c| c.is_ascii_uppercase()),
                s.chars().any(|c| c.is_ascii_punctuation()),
            ]
        })
    });
    let strength = move || checks.get().into_iter().filter(|met| *met).count() * 20;
    view! {
        <div>
            <PasswordInput value=value placeholder="Your password" label="Password" required=true />
            <SimpleGrid
                cols=4
                spacing="5"
                styles=Styles::default()
                    .style("root", "margin:var(--mantine-spacing-xs) 0 var(--mantine-spacing-md)")
            >
                {(0..4)
                    .map(|index| move || {
                        let score = strength();
                        let active = (index == 0 && !value.with(String::is_empty))
                            || score >= (index + 1) * 25;
                        let color = if score > 80 {
                            "teal"
                        } else if score > 50 {
                            "yellow"
                        } else {
                            "red"
                        };
                        view! {
                            <Progress
                                value=if active { 100.0 } else { 0.0 }
                                color=color
                                size="4"
                                aria_label=format!("Password strength segment {}", index + 1)
                                styles=Styles::default().style("section", "transition-duration:0ms")
                            />
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
            {requirements
                .into_iter()
                .enumerate()
                .map(|(index, label)| move || {
                    let (icon, color) = if checks.get()[index] {
                        (tb::TbCheckOutline, "teal")
                    } else {
                        (tb::TbXOutline, "red")
                    };
                    view! {
                        <Text
                            color=format!(
                                "light-dark(var(--mantine-color-{color}-9), var(--mantine-color-{color}-text))",
                            )
                            size="sm"
                            styles=Styles::default().style("root", "margin-top:5px")
                        >
                            <Center inline=true>
                                <Icon icon=icon width="14" height="14" style="stroke-width:1.5" />
                                <span style="margin-left:7px">{label}</span>
                            </Center>
                        </Text>
                    }
                })
                .collect_view()}
        </div>
    }
}
