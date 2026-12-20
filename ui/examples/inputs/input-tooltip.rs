use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn InputTooltip() -> impl IntoView {
    let opened = RwSignal::new(false);
    let value = RwSignal::new(String::new());
    let valid = move || value.get().trim().chars().count() >= 6;
    let label = Signal::derive(move || {
        if valid() {
            "All good!"
        } else {
            "Password must include at least 6 characters"
        }
        .to_owned()
    });
    view! {
        <TextInput
            label="Tooltip shown on icon hover"
            placeholder="Your email"
            styles=Styles::default().style("wrapper", "--input-right-section-pointer-events:all")
            right_section=move || {
                view! {
                    <Tooltip
                        label=String::from("We store your data securely")
                        position="top-end"
                        with_arrow=true
                    >
                        <span
                            tabindex="0"
                            style="cursor:help;display:flex;color:var(--mantine-color-dimmed)"
                        >
                            <Icon
                                icon=tb::TbInfoCircleOutline
                                width="18"
                                height="18"
                                style="stroke-width:1.5;"
                            />
                        </span>
                    </Tooltip>
                }
            }
        />
        <div
            class="input-tooltip-field"
            on:focusin=move |_| opened.set(true)
            on:focusout=move |_| opened.set(false)
        >
            <Tooltip label=label position="bottom-start" with_arrow=true opened=opened>
                <PasswordInput
                    label="Tooltip shown onFocus"
                    required=true
                    placeholder="Your password"
                    styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
                    value=value
                />
            </Tooltip>
        </div>
    }
}
