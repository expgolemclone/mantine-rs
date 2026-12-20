use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn ButtonCopy() -> impl IntoView {
    let copied = RwSignal::new(false);
    view! {
        <Tooltip
            label=Signal::derive(move || {
                if copied.get() { "Link copied!" } else { "Copy link" }.to_owned()
            })
            position="bottom"
            radius="xl"
            offset=5.0
        >
            <CopyButton
                value=String::from("https://github.com/expgolemclone/mantine-rs")
                copied=copied
                styles=Styles::default().class("root", "button-copy-button")
            >
                <span style="display:flex;align-items:center;gap:22px">
                    "Copy link to clipboard"
                    <Icon
                        icon=Signal::derive(move || {
                            if copied.get() { tb::TbCheckOutline } else { tb::TbCopyOutline }
                        })
                        width="20"
                        height="20"
                        style="stroke-width:1.5"
                    />
                </span>
            </CopyButton>
        </Tooltip>
    }
}
