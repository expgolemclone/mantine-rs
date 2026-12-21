use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn UserInfoIcons() -> impl IntoView {
    view! {
        <Group wrap="nowrap" styles=Styles::default().style("root", "overflow-wrap:anywhere")>
            <Avatar src="assets/avatar-2.png" size="94" radius="md" alt="Robert Glassbreaker" />
            <div>
                <Text
                    font_size="xs"
                    weight="700"
                    color="dimmed"
                    styles=Styles::default().style("root", "text-transform:uppercase")
                >
                    "Software engineer"
                </Text>
                <Text
                    font_size="lg"
                    weight="500"
                    styles=Styles::default().class("root", "user-info-icons-name")
                >
                    "Robert Glassbreaker"
                </Text>
                <Group
                    wrap="nowrap"
                    gap="10"
                    styles=Styles::default().style("root", "margin-top:3px")
                >
                    <span class="user-info-icons-icon">
                        <Icon
                            icon=tb::TbAtOutline
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    </span>
                    <Text font_size="xs" color="dimmed">
                        "robert@glassbreaker.io"
                    </Text>
                </Group>
                <Group
                    wrap="nowrap"
                    gap="10"
                    styles=Styles::default().style("root", "margin-top:5px")
                >
                    <span class="user-info-icons-icon">
                        <Icon
                            icon=tb::TbPhoneCallOutline
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    </span>
                    <Text font_size="xs" color="dimmed">
                        "+11 (876) 890 56 23"
                    </Text>
                </Group>
            </div>
        </Group>
    }
}
