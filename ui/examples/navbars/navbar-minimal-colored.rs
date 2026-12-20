use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn NavbarMinimalColored() -> impl IntoView {
    let links = [
        ("Home", tb::TbHome2Outline),
        ("Dashboard", tb::TbGaugeOutline),
        ("Analytics", tb::TbDeviceDesktopAnalyticsOutline),
        ("Releases", tb::TbCalendarStatsOutline),
        ("Account", tb::TbUserOutline),
        ("Security", tb::TbFingerprintOutline),
        ("Settings", tb::TbSettingsOutline),
    ];
    let active = RwSignal::new("Analytics");
    view! {
        <nav class="navbar-minimal-colored-navbar">
            <Center>
                <img
                    style="filter:grayscale(1) brightness(4)"
                    width="30"
                    height="30"
                    src="assets/mantine.svg"
                    alt="Mantine"
                />
            </Center>
            <div class="navbar-minimal-colored-navbar-main">
                <Stack justify="center" gap="0">
                    {links
                        .into_iter()
                        .map(|(label, icon)| {
                            view! {
                                <Tooltip label=label.to_owned() position="right">
                                    <UnstyledButton
                                        styles=Styles::default()
                                            .class("root", "navbar-minimal-colored-link")
                                        attr:aria-label=label
                                        attr:data-active=move || {
                                            (active.get() == label).then_some("")
                                        }
                                        on:click=move |_| active.set(label)
                                    >
                                        <Icon
                                            icon=icon
                                            width="20"
                                            height="20"
                                            style="stroke-width:1.5"
                                        />
                                    </UnstyledButton>
                                </Tooltip>
                            }
                        })
                        .collect_view()}
                </Stack>
            </div>
            <Stack justify="center" gap="0">
                <Tooltip label=String::from("Change account") position="right">
                    <UnstyledButton
                        styles=Styles::default().class("root", "navbar-minimal-colored-link")
                        attr:aria-label="Change account"
                    >
                        <Icon
                            icon=tb::TbSwitchHorizontalOutline
                            width="20"
                            height="20"
                            style="stroke-width:1.5;"
                        />
                    </UnstyledButton>
                </Tooltip>
                <Tooltip label=String::from("Logout") position="right">
                    <UnstyledButton
                        styles=Styles::default().class("root", "navbar-minimal-colored-link")
                        attr:aria-label="Logout"
                    >
                        <Icon
                            icon=tb::TbLogoutOutline
                            width="20"
                            height="20"
                            style="stroke-width:1.5;"
                        />
                    </UnstyledButton>
                </Tooltip>
            </Stack>
        </nav>
    }
}
