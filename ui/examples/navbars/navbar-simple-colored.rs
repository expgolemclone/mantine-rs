use crate::logo::MantineLogo;
use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn NavbarSimpleColored() -> impl IntoView {
    let links = [
        ("Notifications", tb::TbBellRingingOutline),
        ("Billing", tb::TbReceipt2Outline),
        ("Security", tb::TbFingerprintOutline),
        ("SSH Keys", tb::TbKeyOutline),
        ("Databases", tb::TbDatabaseImportOutline),
        ("Authentication", tb::TbAuth2faOutline),
        ("Other Settings", tb::TbSettingsOutline),
    ];
    let active = RwSignal::new("Billing");
    view! {
        <nav class="navbar-simple-colored-navbar">
            <div class="navbar-simple-colored-navbar-main">
                <Group
                    styles=Styles::default().class("root", "navbar-simple-colored-header")
                    justify="space-between"
                >
                    <MantineLogo inverted=true />
                    <Code attr:style="font-weight:700" attr:data-version="">
                        "v3.1.2"
                    </Code>
                </Group>
                {links
                    .into_iter()
                    .map(|(label, icon)| {
                        view! {
                            <a
                                class="navbar-simple-colored-link"
                                href="#"
                                data-active=move || (active.get() == label).then_some("")
                                on:click=move |ev| {
                                    ev.prevent_default();
                                    active.set(label);
                                }
                            >
                                <span class="navbar-simple-colored-link-icon">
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
                    .collect_view()}
            </div>
            <div class="navbar-simple-colored-footer">
                <a
                    class="navbar-simple-colored-link"
                    href="#"
                    on:click=move |ev| ev.prevent_default()
                >
                    <span class="navbar-simple-colored-link-icon">
                        <Icon
                            icon=tb::TbSwitchHorizontalOutline
                            width="24"
                            height="24"
                            style="stroke-width:1.5;"
                        />
                    </span>
                    <span>"Change account"</span>
                </a>
                <a
                    class="navbar-simple-colored-link"
                    href="#"
                    on:click=move |ev| ev.prevent_default()
                >
                    <span class="navbar-simple-colored-link-icon">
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
