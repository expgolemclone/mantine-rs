use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn InputValidation() -> impl IntoView {
    view! {
        <TextInput
            label="Custom validation styles"
            error=String::from("Invalid email")
            default_value="hello!gmail.com"
            styles=Styles::default().class("input", "input-validation-invalid")
            right_section=move || {
                view! {
                    <span class="input-validation-icon">
                        <Icon
                            icon=tb::TbAlertTriangleOutline
                            width="18"
                            height="18"
                            style="stroke-width:1.5;"
                        />
                    </span>
                }
            }
        />
    }
}
