#![cfg(target_arch = "wasm32")]

use leptos::prelude::*;
use wasm_bindgen::prelude::*;

mod logo;
mod sortable;
include!(concat!(env!("OUT_DIR"), "/examples.rs"));

#[wasm_bindgen]
pub fn mount(root: web_sys::HtmlElement, id: String) {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to(root, move || {
        view! {
            <mantine::MantineThemeProvider theme=mantine::Theme::default()>
                {render(&id)}
            </mantine::MantineThemeProvider>
        }
    })
    .forget();
}
