use leptos::prelude::*;
use mantine::*;
use wasm_bindgen::prelude::*;

#[component]
fn Examples() -> impl IntoView {
    let data = vec![
        TreeNode::new("a", "Folder").branch(vec![
            TreeNode::new("b", "First"),
            TreeNode::new("c", "Second"),
        ]),
        TreeNode::new("d", "Other"),
    ];
    let scheme = if document()
        .document_element()
        .unwrap()
        .get_attribute("data-mantine-color-scheme")
        .as_deref()
        == Some("dark")
    {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    let drawer = RwSignal::new(false);
    view! {
        <MantineProvider color_scheme=scheme>
            <main id="rust">
                <div><Button>"Action"</Button></div>
                <div><Button color="red" variant="subtle" size="md" radius="xl" left_section=||"L">"Action"</Button></div>
                <div><Button variant="outline" color="teal" size="compact-sm" disabled=true>"Locked"</Button></div>
                <div><ActionIcon variant="subtle" size="xl" attr:aria-label="Open" on:click=move|_|drawer.set(true)>"+"</ActionIcon></div>
                <div><CloseButton attr:aria-label="Close"/></div>
                <div><Toggle>"Toggle"</Toggle></div>
                <div><TextInput size="md" input_type="search" left_section=||"?" placeholder="Search" label="Query"/></div>
                <div><TextInput label="Field" required=true description="Help" error="Error"/></div>
                <div><Textarea rows=3 label="Bio"/></div>
                <div><PasswordInput label="Secret"/></div>
                <div><NativeSelect label="Pick" data=choices(["One","Two"])/></div>
                <div><Tree data controller=TreeController::new() select_on_click=true level_offset="md" attr:aria-label="Tree"/></div>
                <div><Progress value=42.0 size="sm"/></div>
                <div><Loader kind="dots"/></div>
                <div><Paper with_border=true padding="md" radius="md">"Card"</Paper></div>
                <div><RingProgress sections=vec![RingSection::new(30.,"blue")]/></div>
                <div><SemiCircleProgress value=40.0/></div>
                <div><Burger opened=true attr:aria-label="Menu"/></div>
            </main>
            <Drawer opened=drawer on_close=Callback::new(move|_|drawer.set(false)) title="Dialog" duration=0>
                "Dialog content"
            </Drawer>
        </MantineProvider>
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(|| view! { <Examples/> });
}
