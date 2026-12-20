use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn TableOfContentsFloating() -> impl IntoView {
    let active = RwSignal::new(2usize);
    let links = [
        ("Usage", "#usage", 1),
        ("Position and placement", "#position", 1),
        ("With other overlays", "#overlays", 1),
        ("Manage focus", "#focus", 1),
        ("Examples", "#1", 1),
        ("Show on focus", "#2", 2),
        ("Show on hover", "#3", 2),
        ("With form", "#4", 2),
    ];
    view! {
        <nav class="table-of-contents-floating-root" aria-label="Table of contents">
            <Group styles=Styles::default()
                .style("root", "margin-bottom:var(--mantine-spacing-md)")>
                <Icon
                    icon=tb::TbListSearchOutline
                    width="18"
                    height="18"
                    style="stroke-width:1.5;"
                />
                <Text>"Table of contents"</Text>
            </Group>
            <div
                class="table-of-contents-floating-indicator"
                style:transform=move || {
                    format!(
                        "translateY(calc({} * var(--link-height) + var(--indicator-offset)))",
                        active.get(),
                    )
                }
            ></div>
            {links
                .into_iter()
                .enumerate()
                .map(|(index, (label, link, order))| {
                    view! {
                        <a
                            href=link
                            class="table-of-contents-floating-link"
                            class:table-of-contents-floating-link-active=move || {
                                active.get() == index
                            }
                            aria-current=move || (active.get() == index).then_some("location")
                            style:padding-left=format!("calc({order} * var(--mantine-spacing-md))")
                            on:click=move |ev| {
                                ev.prevent_default();
                                active.set(index);
                            }
                        >
                            {label}
                        </a>
                    }
                })
                .collect_view()}
        </nav>
    }
}
