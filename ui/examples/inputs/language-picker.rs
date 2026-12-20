use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn LanguagePicker() -> impl IntoView {
    let languages = [
        ("English", "assets/english.png"),
        ("German", "assets/german.png"),
        ("Italian", "assets/italian.png"),
        ("French", "assets/french.png"),
        ("Polish", "assets/polish.png"),
    ];
    let opened = RwSignal::new(false);
    let selected = RwSignal::new(languages[0]);
    view! {
        <Menu opened=opened radius="md" width="target">
            <MenuTarget>
                <UnstyledButton
                    styles=Styles::default().class("root", "language-picker-control")
                    attr:data-expanded=move || opened.get().then_some("")
                >
                    <Group gap="xs">
                        <Image
                            src=Signal::derive(move || selected.get().1.to_owned())
                            width="22"
                            height="22"
                            alt=""
                        />
                        <span class="language-picker-label">{move || selected.get().0}</span>
                    </Group>
                    <span class="language-picker-icon">
                        <Icon
                            icon=tb::TbChevronDownOutline
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    </span>
                </UnstyledButton>
            </MenuTarget>
            <MenuDropdown>
                {languages
                    .into_iter()
                    .map(|(label, image)| {
                        view! {
                            <MenuItem
                                left_section=move || {
                                    view! {
                                        <Image src=image.to_owned() width="18" height="18" alt="" />
                                    }
                                }
                                on_select=Callback::new(move |_| selected.set((label, image)))
                            >
                                {label}
                            </MenuItem>
                        }
                    })
                    .collect_view()}
            </MenuDropdown>
        </Menu>
    }
}
