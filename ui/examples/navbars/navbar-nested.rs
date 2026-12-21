use crate::logo::MantineLogo;
use crate::navbar_links_group::LinksGroup;
use crate::user_button::UserButton;
use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn NavbarNested() -> impl IntoView {
    view! {
        <nav class="navbar-nested-navbar">
            <div class="navbar-nested-header">
                <Group justify="space-between">
                    <MantineLogo style="width:120px" />
                    <Code attr:style="font-weight:700">"v3.1.2"</Code>
                </Group>
            </div>
            <div class="navbar-nested-links" style="overflow:auto">
                <div class="navbar-nested-links-inner">
                    <LinksGroup
                        label="Dashboard"
                        icon=move || {
                            view! {
                                <Icon
                                    icon=tb::TbGaugeOutline
                                    width="18"
                                    height="18"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                    />
                    <LinksGroup
                        label="Market news"
                        icon=move || {
                            view! {
                                <Icon
                                    icon=tb::TbNotesOutline
                                    width="18"
                                    height="18"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                        initially_opened=true
                        links=vec!["Overview", "Forecasts", "Outlook", "Real time"]
                    />
                    <LinksGroup
                        label="Releases"
                        icon=move || {
                            view! {
                                <Icon
                                    icon=tb::TbCalendarStatsOutline
                                    width="18"
                                    height="18"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                        links=vec!["Upcoming releases", "Previous releases", "Releases schedule"]
                    />
                    <LinksGroup
                        label="Analytics"
                        icon=move || {
                            view! {
                                <Icon
                                    icon=tb::TbPresentationAnalyticsOutline
                                    width="18"
                                    height="18"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                    />
                    <LinksGroup
                        label="Contracts"
                        icon=move || {
                            view! {
                                <Icon
                                    icon=tb::TbFileAnalyticsOutline
                                    width="18"
                                    height="18"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                    />
                    <LinksGroup
                        label="Settings"
                        icon=move || {
                            view! {
                                <Icon
                                    icon=tb::TbAdjustmentsOutline
                                    width="18"
                                    height="18"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                    />
                    <LinksGroup
                        label="Security"
                        icon=move || {
                            view! {
                                <Icon
                                    icon=tb::TbLockOutline
                                    width="18"
                                    height="18"
                                    style="stroke-width:1.5;"
                                />
                            }
                        }
                        links=vec!["Enable 2FA", "Change password", "Recovery codes"]
                    />
                </div>
            </div>
            <div class="navbar-nested-footer">
                <UserButton />
            </div>
        </nav>
    }
}
