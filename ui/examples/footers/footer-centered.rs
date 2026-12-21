use crate::logo::MantineLogo;
use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn FooterCentered() -> impl IntoView {
    view! {
        <footer class="footer-centered-footer">
            <div class="footer-centered-inner">
                <MantineLogo />
                <Group styles=Styles::default()
                    .class(
                        "root",
                        "footer-centered-links",
                    )>
                    {["Contact", "Privacy", "Blog", "Store", "Careers"]
                        .into_iter()
                        .map(|label| {
                            view! {
                                <Anchor
                                    href="#"
                                    color="dimmed"
                                    size="sm"
                                    styles=Styles::default().style("root", "line-height:1")
                                    on:click=move |ev| ev.prevent_default()
                                >
                                    {label}
                                </Anchor>
                            }
                        })
                        .collect_view()}
                </Group>
                <Flex gap="xs" justify="flex-end" wrap="nowrap">
                    <ActionIcon size="lg" variant="default" radius="xl" attr:aria-label="Twitter">
                        <Icon
                            icon=tb::TbBrandTwitterOutline
                            width="18"
                            height="18"
                            style="stroke-width:1.5;"
                        />
                    </ActionIcon>
                    <ActionIcon size="lg" variant="default" radius="xl" attr:aria-label="YouTube">
                        <Icon
                            icon=tb::TbBrandYoutubeOutline
                            width="18"
                            height="18"
                            style="stroke-width:1.5;"
                        />
                    </ActionIcon>
                    <ActionIcon size="lg" variant="default" radius="xl" attr:aria-label="Instagram">
                        <Icon
                            icon=tb::TbBrandInstagramOutline
                            width="18"
                            height="18"
                            style="stroke-width:1.5;"
                        />
                    </ActionIcon>
                </Flex>
            </div>
        </footer>
    }
}
