use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn DropzoneButton() -> impl IntoView {
    let controller = FileController::new();
    let message = RwSignal::new("Upload resume".to_owned());
    view! {
        <div class="dropzone-button-wrapper">
            <Dropzone
                controller=controller
                styles=Styles::default().class("root", "dropzone-button-dropzone")
                radius="md"
                accept="application/pdf"
                max_size=30.0 * 1024.0 * 1024.0
                aria_label="Drop files here"
                on_drop=Callback::new(move |files: Vec<web_sys::File>| {
                    message.set(files.iter().map(|file| file.name()).collect::<Vec<_>>().join(", "))
                })
                on_reject=Callback::new(move |_| {
                    message.set("Choose a PDF smaller than 30 MB".to_owned())
                })
            >
                <div style="pointer-events:none">
                    <Center styles=Styles::default().style("root", "line-height:0")>
                        <DropzoneAccept>
                            <Icon
                                icon=tb::TbDownloadOutline
                                width="50"
                                height="50"
                                style="stroke-width:1.5;color:var(--mantine-color-blue-6)"
                            />
                        </DropzoneAccept>
                        <DropzoneReject>
                            <Icon
                                icon=tb::TbXOutline
                                width="50"
                                height="50"
                                style="stroke-width:1.5;color:var(--mantine-color-red-6)"
                            />
                        </DropzoneReject>
                        <DropzoneIdle>
                            <span class="dropzone-button-icon">
                                <Icon
                                    icon=tb::TbCloudUploadOutline
                                    width="50"
                                    height="50"
                                    style="stroke-width:1.5;"
                                />
                            </span>
                        </DropzoneIdle>
                    </Center>
                    <Text
                        weight="700"
                        font_size="lg"
                        styles=Styles::default()
                            .style(
                                "root",
                                "text-align:center;overflow-wrap:anywhere;margin-top:var(--mantine-spacing-xl)",
                            )
                    >
                        <DropzoneAccept>"Drop files here"</DropzoneAccept>
                        <DropzoneReject>"PDF file less than 30 MB"</DropzoneReject>
                        <DropzoneIdle>{move || message.get()}</DropzoneIdle>
                    </Text>
                    <Text styles=Styles::default()
                        .class(
                            "root",
                            "dropzone-button-description",
                        )>
                        "Drag'n'drop files here to upload. We can accept only "<i>".pdf"</i>
                        " files that are less than 30 MB in size."
                    </Text>
                </div>
            </Dropzone>
            <Button
                styles=Styles::default().class("root", "dropzone-button-control")
                size="md"
                radius="xl"
                on:click=move |_| controller.open()
            >
                "Select files"
            </Button>
        </div>
    }
}
