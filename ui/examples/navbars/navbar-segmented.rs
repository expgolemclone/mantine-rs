use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn NavbarSegmented() -> impl IntoView {
    let account = [
        ("Notifications", tb::TbBellRingingOutline),
        ("Billing", tb::TbReceipt2Outline),
        ("Security", tb::TbFingerprintOutline),
        ("SSH Keys", tb::TbKeyOutline),
        ("Databases", tb::TbDatabaseImportOutline),
        ("Authentication", tb::TbAuth2faOutline),
        ("Other Settings", tb::TbSettingsOutline),
    ];
    let active = RwSignal::new("Billing");
    let system = [
        ("Orders", tb::TbShoppingCartOutline),
        ("Receipts", tb::TbLicenseOutline),
        ("Reviews", tb::TbMessage2Outline),
        ("Messages", tb::TbMessagesOutline),
        ("Customers", tb::TbUsersOutline),
        ("Refunds", tb::TbReceiptRefundOutline),
        ("Files", tb::TbFileAnalyticsOutline),
    ];
    let section = RwSignal::new("Account".to_owned());
    view! {
        <nav class="navbar-segmented-navbar">
            <div>
                <Text
                    weight="500"
                    size="sm"
                    color="dimmed"
                    styles=Styles::default()
                        .class("root", "navbar-segmented-title")
                        .style("root", "margin-bottom:var(--mantine-spacing-xs)")
                >
                    "bgluesticker@mantine.dev"
                </Text>
                <SegmentedControl
                    value=section
                    full_width=true
                    data=choices(["Account", "System"])
                />
            </div>
            <div class="navbar-segmented-navbar-main">
                {move || {
                    let links = if section.get() == "Account" { account } else { system };
                    links
                        .into_iter()
                        .map(|(label, icon)| {
                            view! {
                                <a
                                    class="navbar-segmented-link"
                                    href="#"
                                    data-active=move || (active.get() == label).then_some("")
                                    on:click=move |ev| {
                                        ev.prevent_default();
                                        active.set(label);
                                    }
                                >
                                    <span class="navbar-segmented-link-icon">
                                        <Icon
                                            icon=icon
                                            width="100%"
                                            height="100%"
                                            style="stroke-width:1.5"
                                        />
                                    </span>
                                    <span>{label}</span>
                                </a>
                            }
                        })
                        .collect_view()
                }}
            </div>
            <div class="navbar-segmented-footer">
                <a class="navbar-segmented-link" href="#" on:click=move |ev| ev.prevent_default()>
                    <span class="navbar-segmented-link-icon">
                        <Icon
                            icon=tb::TbSwitchHorizontalOutline
                            width="24"
                            height="24"
                            style="stroke-width:1.5;"
                        />
                    </span>
                    <span>"Change account"</span>
                </a>
                <a class="navbar-segmented-link" href="#" on:click=move |ev| ev.prevent_default()>
                    <span class="navbar-segmented-link-icon">
                        <Icon
                            icon=tb::TbLogoutOutline
                            width="24"
                            height="24"
                            style="stroke-width:1.5;"
                        />
                    </span>
                    <span>"Logout"</span>
                </a>
            </div>
        </nav>
    }
}
