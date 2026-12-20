use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn LinksGroup(
    label: &'static str,
    #[prop(into)] icon: ViewFnOnce,
    #[prop(optional)] initially_opened: bool,
    #[prop(optional)] links: Vec<&'static str>,
) -> impl IntoView {
    let opened = RwSignal::new(initially_opened);
    let nested = !links.is_empty();
    view! {
        <UnstyledButton
            styles=Styles::default().class("root", "navbar-links-group-control")
            attr:aria-expanded=move || nested.then(|| opened.get().to_string())
            on:click=move |_| opened.update(|v| *v = !*v)
        >
            <Group justify="space-between" gap="0">
                <Flex align="center" gap="md">
                    <ThemeIcon variant="light" size="30">
                        {icon.run()}
                    </ThemeIcon>
                    <span>{label}</span>
                </Flex>
                {nested
                    .then(|| {
                        view! {
                            <span
                                class="navbar-links-group-chevron"
                                style:transform=move || {
                                    if opened.get() { "rotate(-90deg)" } else { "none" }
                                }
                            >
                                <Icon
                                    icon=tb::TbChevronRightOutline
                                    width="16"
                                    height="16"
                                    style="stroke-width:1.5;"
                                />
                            </span>
                        }
                    })}
            </Group>
        </UnstyledButton>
        {nested
            .then(|| {
                view! {
                    <Collapse expanded=opened>
                        {links
                            .into_iter()
                            .map(|link| {
                                view! {
                                    <a
                                        class="navbar-links-group-link"
                                        href="#"
                                        on:click=move |ev| ev.prevent_default()
                                    >
                                        {link}
                                    </a>
                                }
                            })
                            .collect_view()}
                    </Collapse>
                }
            })}
    }
}
#[component]
pub fn NavbarLinksGroup() -> impl IntoView {
    view! {
        <div style="min-height:220px;padding:var(--mantine-spacing-md)">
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
        </div>
    }
}
