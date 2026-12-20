use crate::user_button::UserButton;
use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn NavbarSearch() -> impl IntoView {
    let links = [
        (tb::TbBulbOutline, "Activity", 3),
        (tb::TbCheckboxOutline, "Tasks", 4),
        (tb::TbUserOutline, "Contacts", 0),
    ];
    let collections = [
        ("👍", "Sales"),
        ("🚚", "Deliveries"),
        ("💸", "Discounts"),
        ("💰", "Profits"),
        ("✨", "Reports"),
        ("🛒", "Orders"),
        ("📅", "Events"),
        ("🙈", "Debts"),
        ("💁‍♀️", "Customers"),
    ];
    let search = RwSignal::new(String::new());
    view! {
        <nav class="navbar-search-navbar">
            <div class="navbar-search-section">
                <UserButton />
            </div>
            <TextInput
                value=search
                placeholder="Search"
                size="xs"
                aria_label="Search"
                left_section=move || {
                    view! {
                        <Icon
                            icon=tb::TbSearchOutline
                            width="12"
                            height="12"
                            style="stroke-width:1.5;"
                        />
                    }
                }
                right_section=move || {
                    view! { <Code>"Ctrl + K"</Code> }
                }
                styles=Styles::default()
                    .style("wrapper", "--input-right-section-width:70px")
                    .style("section", "pointer-events:none")
                    .style("root", "margin-bottom:var(--mantine-spacing-sm)")
            />
            <div class="navbar-search-section">
                <div class="navbar-search-main-links">
                    {links
                        .into_iter()
                        .map(|(icon, label, count)| {
                            view! {
                                <UnstyledButton styles=Styles::default()
                                    .class("root", "navbar-search-main-link")>
                                    <div class="navbar-search-main-link-inner">
                                        <span class="navbar-search-main-link-icon">
                                            <Icon
                                                icon=icon
                                                width="20"
                                                height="20"
                                                style="stroke-width:1.5"
                                            />
                                        </span>
                                        <span>{label}</span>
                                    </div>
                                    {(count > 0)
                                        .then(|| {
                                            view! {
                                                <Badge
                                                    size="sm"
                                                    variant="filled"
                                                    styles=Styles::default()
                                                        .class("root", "navbar-search-main-link-badge")
                                                >
                                                    {count}
                                                </Badge>
                                            }
                                        })}
                                </UnstyledButton>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
            <div class="navbar-search-section">
                <Group
                    styles=Styles::default().class("root", "navbar-search-collections-header")
                    justify="space-between"
                >
                    <Text size="xs" weight="500" color="dimmed">
                        "Collections"
                    </Text>
                    <Tooltip
                        label=String::from("Create collection")
                        with_arrow=true
                        position="right"
                    >
                        <ActionIcon variant="default" size="18" attr:aria-label="Create collection">
                            <Icon
                                icon=tb::TbPlusOutline
                                width="12"
                                height="12"
                                style="stroke-width:1.5;"
                            />
                        </ActionIcon>
                    </Tooltip>
                </Group>
                <div class="navbar-search-collections">
                    {move || {
                        let query = search.get().trim().to_lowercase();
                        collections
                            .into_iter()
                            .filter(|(_, label)| label.to_lowercase().contains(&query))
                            .map(|(emoji, label)| {
                                view! {
                                    <a
                                        class="navbar-search-collection-link"
                                        href="#"
                                        on:click=move |ev| ev.prevent_default()
                                    >
                                        <span style="margin-right:9px;font-size:16px">{emoji}</span>
                                        {label}
                                    </a>
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </div>
        </nav>
    }
}
