use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn SocialButtons() -> impl IntoView {
    view! {
        <Group
            justify="center"
            styles=Styles::default().style("root", "padding:var(--mantine-spacing-md)")
        >
            <Button
                variant="default"
                left_section=move || view! { <img src="assets/google.svg" width="14" alt="" /> }
            >
                "Continue with Google"
            </Button>
            <Button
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
                on:click=move |_| {
                    let _ = window()
                        .open_with_url_and_target_and_features(
                            "https://twitter.com/mantinedev",
                            "_blank",
                            "noopener,noreferrer",
                        );
                }
            >
                "Follow on Twitter"
            </Button>
            <Button
                styles=Styles::default().class("root", "social-buttons-facebook-button")
                left_section=move || {
                    view! {
                        <Icon
                            icon=tb::TbBrandFacebookFilled
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    }
                }
            >
                "Sign in with Facebook"
            </Button>
            <Button
                styles=Styles::default().class("root", "social-buttons-github-button")
                left_section=move || {
                    view! {
                        <Icon
                            icon=tb::TbBrandGithubFilled
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    }
                }
            >
                "Login with GitHub"
            </Button>
            <Button
                styles=Styles::default().class("root", "social-buttons-discord-button")
                left_section=move || {
                    view! {
                        <Icon
                            icon=tb::TbBrandDiscordFilled
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    }
                }
            >
                "Join Discord community"
            </Button>
        </Group>
    }
}
