use crate::{Button, CloseButton, classes as c, input::Field, theme::*};
use leptos::prelude::*;
use std::time::Duration;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Blob, File, HtmlAnchorElement, HtmlInputElement, Url};

pub(crate) fn clipboard_handler(
    value: Signal<String>,
    timeout: u64,
    copied: RwSignal<bool>,
    on_copy: Option<Callback<bool>>,
) -> Callback<web_sys::MouseEvent> {
    let sequence = StoredValue::new(0u64);
    Callback::new(move |_| {
        let token = sequence.get_value() + 1;
        sequence.set_value(token);
        let promise = window()
            .navigator()
            .clipboard()
            .write_text(&value.get_untracked());
        spawn_local(async move {
            let success = JsFuture::from(promise).await.is_ok();
            if sequence.try_get_value() != Some(token) {
                return;
            }
            copied.set(success);
            if let Some(f) = on_copy {
                f.run(success);
            }
            if success {
                set_timeout(
                    move || {
                        if sequence.try_get_value() == Some(token) {
                            copied.try_set(false);
                        }
                    },
                    Duration::from_millis(timeout),
                );
            }
        });
    })
}

#[component]
pub fn CopyButton(
    #[prop(into)] value: Signal<String>,
    #[prop(default = 2000)] timeout: u64,
    #[prop(optional)] copied: Option<RwSignal<bool>>,
    #[prop(optional)] on_copy: Option<Callback<bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let copied = copied.unwrap_or_else(|| RwSignal::new(false));
    let copy = clipboard_handler(value, timeout, copied, on_copy);
    view! {<Button disabled styles attr:data-copied=move||flag(copied.get()) on:click=move|e|copy.run(e)>
        {children.map(|f|f()).unwrap_or_else(||(move||if copied.get(){"Copied"}else{"Copy"}).into_any())}
    </Button>}
}

pub fn download_blob(blob: &Blob, name: &str) -> Result<(), wasm_bindgen::JsValue> {
    let anchor = document()
        .create_element("a")?
        .unchecked_into::<HtmlAnchorElement>();
    let url = Url::create_object_url_with_blob(blob)?;
    anchor.set_href(&url);
    anchor.set_download(name);
    anchor.set_rel("noopener");
    anchor.set_hidden(true);
    document().body().unwrap().append_child(&anchor)?;
    anchor.click();
    anchor.remove();
    set_timeout(
        move || {
            let _ = Url::revoke_object_url(&url);
        },
        Duration::from_secs(1),
    );
    Ok(())
}

#[component]
pub fn DownloadTrigger(
    #[prop(into)] file_name: String,
    #[prop(optional, into)] data: Signal<Vec<u8>>,
    #[prop(optional, into)] text: Option<Signal<String>>,
    #[prop(default="application/octet-stream".into(),into)] mime_type: String,
    #[prop(optional)] on_download: Option<Callback<bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let download = move |_| {
        let bytes = text.map_or_else(|| data.get_untracked(), |s| s.get_untracked().into_bytes());
        let bytes = js_sys::Uint8Array::from(bytes.as_slice());
        let parts = js_sys::Array::of1(&bytes);
        let opts = web_sys::BlobPropertyBag::new();
        opts.set_type(&mime_type);
        let downloaded = Blob::new_with_u8_array_sequence_and_options(&parts, &opts)
            .and_then(|b| download_blob(&b, &file_name))
            .is_ok();
        if let Some(f) = on_download {
            f.run(downloaded);
        }
    };
    view! {<Button disabled styles on:click=download>{children()}</Button>}
}

#[derive(Clone, Copy)]
pub struct FileController {
    pub(crate) input: NodeRef<leptos::html::Input>,
    pub files: RwSignal<Vec<File>, LocalStorage>,
}
impl FileController {
    pub fn new() -> Self {
        Self {
            input: NodeRef::new(),
            files: RwSignal::new_local(vec![]),
        }
    }
    pub fn open(self) {
        if let Some(el) = self.input.get_untracked() {
            el.click();
        }
    }
    pub fn reset(self) {
        if let Some(el) = self.input.get_untracked() {
            el.set_value("");
        }
        self.files.set(vec![]);
    }
    fn picker(self, options: Picker) -> AnyView {
        let Picker {
            accept,
            multiple,
            name,
            disabled,
            capture,
            required,
            on_change,
        } = options;
        view!{<input node_ref=self.input style="display:none" type="file" capture=opt(capture) name=opt(name)
            disabled=move||disabled.get() multiple=multiple accept=opt(accept) required=required
            on:change=move|ev|{
                let input=event_target::<HtmlInputElement>(&ev);
                let Some(list)=input.files()else{return;};
                let files:Vec<_>=(0..list.length()).filter_map(|i|list.item(i)).collect();
                self.files.set(files.clone());
                if let Some(f)=on_change{f.run(files);}
            }/>}.into_any()
    }
}
impl Default for FileController {
    fn default() -> Self {
        Self::new()
    }
}
struct Picker {
    accept: String,
    multiple: bool,
    name: String,
    disabled: Signal<bool>,
    capture: String,
    required: bool,
    on_change: Option<Callback<Vec<File>>>,
}

#[component]
pub fn FileButton(
    #[prop(optional)] controller: FileController,
    #[prop(optional, into)] accept: String,
    #[prop(optional)] multiple: bool,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] capture: String,
    #[prop(optional)] required: bool,
    #[prop(optional)] on_change: Option<Callback<Vec<File>>>,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let input = controller.picker(Picker {
        accept,
        multiple,
        name,
        disabled,
        capture,
        required,
        on_change,
    });
    view! {{input}<Button disabled styles on:click=move|_|controller.open()>{children()}</Button>}
}

#[component]
pub fn FileInput(
    #[prop(optional)] controller: FileController,
    #[prop(optional, into)] accept: String,
    #[prop(optional)] multiple: bool,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional, into)] capture: String,
    #[prop(optional)] required: bool,
    #[prop(optional)] on_change: Option<Callback<Vec<File>>>,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] label: String,
    #[prop(optional, into)] description: String,
    #[prop(optional, into)] error: Signal<String>,
    #[prop(optional, into)] placeholder: String,
    #[prop(default="sm".into(),into)] size: String,
    #[prop(default="default".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] clearable: bool,
    #[prop(default="Clear".into(),into)] clear_label: String,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let picker = controller.picker(Picker {
        accept,
        multiple,
        name,
        disabled,
        capture,
        required,
        on_change,
    });
    let field = Field {
        name: "FileInput",
        id: id.unwrap_or_else(|| crate::theme::id("file")),
        label,
        description,
        error,
        size,
        variant,
        radius,
        required,
        disabled,
        styles: styles.resolve("FileInput"),
        ..Default::default()
    };
    let hint = field.class("placeholder", c::input::PLACEHOLDER);
    let display = move || {
        controller.files.with(|files| {
            if files.is_empty() {
                view! {<span class=hint.clone()>{placeholder.clone()}</span>}.into_any()
            } else {
                files
                    .iter()
                    .map(File::name)
                    .collect::<Vec<_>>()
                    .join(", ")
                    .into_any()
            }
        })
    };
    let control = view! {<button id=field.id.clone() type="button" class=field.class("input",c::input::INPUT)
    disabled=move||disabled.get() data-disabled=move||flag(disabled.get())
    data-error=move||flag(!error.with(String::is_empty)) data-variant=field.variant.clone()
    aria-describedby=field.described() aria-required=flag(required) aria-readonly=move||flag(readonly.get())
    on:click=move|_|if !readonly.get_untracked(){controller.open();}>{display}</button>};
    let clear = crate::input::RightSection::when(
        move || {
            clearable && !controller.files.with(Vec::is_empty) && !disabled.get() && !readonly.get()
        },
        move || {
            view! {<CloseButton attr:aria-label=clear_label.clone() on:click=move|_|{
                controller.reset();if let Some(f)=on_change{f.run(Vec::new());}
            }/>}
        },
    );
    view! {{picker}{field.wrap(control.into_any(),None,clear,true,true)}}
}
