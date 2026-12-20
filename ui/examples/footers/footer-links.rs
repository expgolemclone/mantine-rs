use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn FooterLinks() -> impl IntoView {
    let groups = [
        ("About", ["Features", "Pricing", "Support", "Forums"]),
        (
            "Project",
            ["Contribute", "Media assets", "Changelog", "Releases"],
        ),
        (
            "Community",
            [
                "Join Discord",
                "Follow on Twitter",
                "Email newsletter",
                "GitHub discussions",
            ],
        ),
    ];
    view! {
        <footer class="footer-links-footer">
            <Container styles=Styles::default().class("root", "footer-links-inner")>
                <div class="footer-links-logo">
                    <span style="display:inline-flex;align-items:center;gap:7px;font-size:21px;font-weight:650;letter-spacing:-0.7px">
                        <img alt="" width="28" height="28" src="assets/mantine.svg" />
                        "Mantine"
                    </span>
                    <Text
                        size="xs"
                        color="dimmed"
                        styles=Styles::default().class("root", "footer-links-description")
                    >
                        "Build fully functional accessible web applications faster than ever"
                    </Text>
                </div>
                <div class="footer-links-groups">
                    {groups
                        .into_iter()
                        .map(|(title, links)| {
                            view! {
                                <div class="footer-links-wrapper">
                                    <Text styles=Styles::default()
                                        .class("root", "footer-links-title")>{title}</Text>
                                    {links
                                        .into_iter()
                                        .map(|label| {
                                            view! {
                                                <a
                                                    class="footer-links-link"
                                                    href="#"
                                                    on:click=move |ev| ev.prevent_default()
                                                >
                                                    {label}
                                                </a>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </Container>
            <Container styles=Styles::default().class("root", "footer-links-after-footer")>
                <Text color="dimmed" size="sm">
                    "© 2020 mantine.dev. All rights reserved."
                </Text>
                <Flex
                    gap="0"
                    styles=Styles::default().class("root", "footer-links-social")
                    justify="flex-end"
                    wrap="nowrap"
                >
                    <ActionIcon color="gray" variant="subtle" size="lg" attr:aria-label="Twitter">
                        <Icon
                            icon=tb::TbBrandTwitterOutline
                            width="18"
                            height="18"
                            style="stroke-width:1.5;"
                        />
                    </ActionIcon>
                    <ActionIcon color="gray" variant="subtle" size="lg" attr:aria-label="YouTube">
                        <Icon
                            icon=tb::TbBrandYoutubeOutline
                            width="18"
                            height="18"
                            style="stroke-width:1.5;"
                        />
                    </ActionIcon>
                    <ActionIcon color="gray" variant="subtle" size="lg" attr:aria-label="Instagram">
                        <Icon
                            icon=tb::TbBrandInstagramOutline
                            width="18"
                            height="18"
                            style="stroke-width:1.5;"
                        />
                    </ActionIcon>
                </Flex>
            </Container>
        </footer>
    }
}
