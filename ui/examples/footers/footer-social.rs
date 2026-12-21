use crate::logo::MantineLogo;
use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn FooterSocial() -> impl IntoView {
    view! {
        <footer class="footer-social-footer">
            <Container styles=Styles::default().class("root", "footer-social-inner")>
                <MantineLogo />
                <Flex
                    gap="0"
                    styles=Styles::default().class("root", "footer-social-links")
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
