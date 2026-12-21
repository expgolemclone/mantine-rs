use crate::logo::MantineLogo;
use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn DoubleNavbar() -> impl IntoView {
    let links = [
        ("Home", tb::TbHome2Outline),
        ("Dashboard", tb::TbGaugeOutline),
        ("Analytics", tb::TbDeviceDesktopAnalyticsOutline),
        ("Releases", tb::TbCalendarStatsOutline),
        ("Account", tb::TbUserOutline),
        ("Security", tb::TbFingerprintOutline),
        ("Settings", tb::TbSettingsOutline),
    ];
    let sections = [
        "Security",
        "Settings",
        "Dashboard",
        "Releases",
        "Account",
        "Orders",
        "Clients",
        "Databases",
        "Pull Requests",
        "Open Issues",
        "Wiki pages",
    ];
    let active = RwSignal::new("Releases");
    let selected = RwSignal::new("Settings");
    view! {
        <nav class="double-navbar-navbar">
            <div class="double-navbar-wrapper">
                <div class="double-navbar-aside">
                    <div class="double-navbar-logo">
                        <MantineLogo mark=true style="height:30px;width:30px" />
                    </div>
                    {links
                        .into_iter()
                        .map(|(label, icon)| {
                            view! {
                                <Tooltip label=label.to_owned() position="right" with_arrow=true>
                                    <UnstyledButton
                                        styles=Styles::default()
                                            .class("root", "double-navbar-main-link")
                                        attr:aria-label=label
                                        attr:data-active=move || {
                                            (active.get() == label).then_some("")
                                        }
                                        on:click=move |_| active.set(label)
                                    >
                                        <Icon
                                            icon=icon
                                            width="22"
                                            height="22"
                                            style="stroke-width:1.5"
                                        />
                                    </UnstyledButton>
                                </Tooltip>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="double-navbar-main">
                    <Title order=4 styles=Styles::default().class("root", "double-navbar-title")>
                        {move || active.get()}
                    </Title>
                    {sections
                        .into_iter()
                        .map(|label| {
                            view! {
                                <a
                                    class="double-navbar-link"
                                    data-active=move || (selected.get() == label).then_some("")
                                    href="#"
                                    on:click=move |ev| {
                                        ev.prevent_default();
                                        selected.set(label);
                                    }
                                >
                                    {label}
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </nav>
    }
}
