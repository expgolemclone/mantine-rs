use crate::{FileController, LoadingOverlay, OptionalPortal, classes::dropzone as css, theme::*};
use gloo_events::{EventListener, EventListenerOptions};
use leptos::{context::Provider, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::{DataTransfer, DragEvent, File, FileList, HtmlInputElement};

pub const MIME_TYPES: &[(&str, &str)] = &[
    ("png", "image/png"),
    ("gif", "image/gif"),
    ("jpeg", "image/jpeg"),
    ("svg", "image/svg+xml"),
    ("webp", "image/webp"),
    ("avif", "image/avif"),
    ("heic", "image/heic"),
    ("heif", "image/heif"),
    ("mp4", "video/mp4"),
    ("zip", "application/zip"),
    ("rar", "application/x-rar"),
    ("7z", "application/x-7z-compressed"),
    ("csv", "text/csv"),
    ("pdf", "application/pdf"),
    ("doc", "application/msword"),
    (
        "docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    ),
    ("xls", "application/vnd.ms-excel"),
    (
        "xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ),
    ("ppt", "application/vnd.ms-powerpoint"),
    (
        "pptx",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    ),
    ("exe", "application/vnd.microsoft.portable-executable"),
];
pub const IMAGE_MIME_TYPE: &[&str] = &[
    MIME_TYPES[0].1,
    MIME_TYPES[1].1,
    MIME_TYPES[2].1,
    MIME_TYPES[3].1,
    MIME_TYPES[4].1,
    MIME_TYPES[5].1,
    MIME_TYPES[6].1,
    MIME_TYPES[7].1,
];
pub const PDF_MIME_TYPE: &[&str] = &[MIME_TYPES[13].1];
pub const MS_WORD_MIME_TYPE: &[&str] = &[MIME_TYPES[14].1, MIME_TYPES[15].1];
pub const MS_EXCEL_MIME_TYPE: &[&str] = &[MIME_TYPES[16].1, MIME_TYPES[17].1];
pub const MS_POWERPOINT_MIME_TYPE: &[&str] = &[MIME_TYPES[18].1, MIME_TYPES[19].1];
pub const EXE_MIME_TYPE: &[&str] = &[MIME_TYPES[20].1];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileError {
    InvalidType,
    TooLarge,
    TooSmall,
    TooManyFiles,
    Custom(String),
}
#[derive(Clone, Debug)]
pub struct FileRejection {
    pub file: File,
    pub errors: Vec<FileError>,
}
#[derive(Clone, Debug, Default)]
pub struct DroppedFiles {
    pub accepted: Vec<File>,
    pub rejected: Vec<FileRejection>,
}

pub fn accepts_file(accept: &str, name: &str, mime: &str) -> bool {
    let mime = mime.to_ascii_lowercase();
    let name = name.to_ascii_lowercase();
    accept.trim().is_empty()
        || accept.split(',').any(|v| {
            let kind = v.trim().to_ascii_lowercase();
            if kind.starts_with('.') {
                name.ends_with(&kind)
            } else if kind == "*/*" {
                true
            } else if let Some(prefix) = kind.strip_suffix("/*") {
                mime.split_once('/').is_some_and(|(base, _)| base == prefix)
            } else {
                kind == mime
            }
        })
}
#[derive(Clone)]
struct DropPolicy {
    multiple: bool,
    accept: String,
    min_size: f64,
    max_size: f64,
    max_files: usize,
    validator: Option<Callback<File, Option<FileError>>>,
    controller: FileController,
    on_drop_any: Option<Callback<DroppedFiles>>,
    on_drop: Option<Callback<Vec<File>>>,
    on_reject: Option<Callback<Vec<FileRejection>>>,
}
impl DropPolicy {
    fn too_many(&self, n: usize) -> bool {
        (!self.multiple && n > 1) || (self.max_files > 0 && n > self.max_files)
    }
    fn valid_drag(&self, data: &DataTransfer) -> bool {
        let items = data.items();
        let mut count = 0;
        for i in 0..items.length() {
            if let Some(item) = items.get(i)
                && item.kind() == "file"
            {
                count += 1;
                let mime = item.type_();
                if let Ok(Some(file)) = item.get_as_file() {
                    if !accepts_file(&self.accept, &file.name(), &file.type_())
                        || file.size() > self.max_size
                        || file.size() < self.min_size
                    {
                        return false;
                    }
                } else if !mime.is_empty()
                    && !self.accept.split(',').any(|s| s.trim().starts_with('.'))
                    && !accepts_file(&self.accept, "", &mime)
                {
                    return false;
                }
            }
        }
        !self.too_many(count)
    }
    fn process(&self, list: FileList) {
        let mut files = DroppedFiles::default();
        for i in 0..list.length() {
            let Some(file) = list.item(i) else { continue };
            let mut errors = Vec::new();
            if !accepts_file(&self.accept, &file.name(), &file.type_()) {
                errors.push(FileError::InvalidType);
            }
            if file.size() > self.max_size {
                errors.push(FileError::TooLarge);
            }
            if file.size() < self.min_size {
                errors.push(FileError::TooSmall);
            }
            if let Some(f) = self.validator
                && let Some(error) = f.run(file.clone())
            {
                errors.push(error);
            }
            if errors.is_empty() {
                files.accepted.push(file);
            } else {
                files.rejected.push(FileRejection { file, errors });
            }
        }
        if self.too_many(files.accepted.len()) {
            files
                .rejected
                .extend(files.accepted.drain(..).map(|file| FileRejection {
                    file,
                    errors: vec![FileError::TooManyFiles],
                }));
        }
        self.controller.files.set(files.accepted.clone());
        if let Some(f) = self.on_drop_any {
            f.run(files.clone());
        }
        if !files.accepted.is_empty()
            && let Some(f) = self.on_drop
        {
            f.run(files.accepted);
        }
        if !files.rejected.is_empty()
            && let Some(f) = self.on_reject
        {
            f.run(files.rejected);
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DropzoneState {
    #[default]
    Idle,
    Accept,
    Reject,
}

pub fn use_dropzone() -> RwSignal<DropzoneState> {
    expect_context()
}
macro_rules! status {
    ($component:ident,$status:ident) => {
        #[component]
        pub fn $component(children: ChildrenFn) -> impl IntoView {
            let state = use_dropzone();
            move || {
                (state.get() == DropzoneState::$status).then(|| view! {<span>{children()}</span>})
            }
        }
    };
}
status!(DropzoneAccept, Accept);
status!(DropzoneIdle, Idle);
status!(DropzoneReject, Reject);

fn is_files(data: &DataTransfer) -> bool {
    data.types()
        .iter()
        .any(|t| t.as_string().as_deref() == Some("Files"))
}
#[component]
pub fn Dropzone(
    #[prop(optional)] controller: FileController,
    #[prop(optional, into)] accept: String,
    #[prop(optional)] min_size: f64,
    #[prop(default=f64::INFINITY)] max_size: f64,
    #[prop(optional)] max_files: usize,
    #[prop(default = true)] multiple: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] loading: Signal<bool>,
    #[prop(optional, into)] name: String,
    #[prop(default="file upload".into(),into)] aria_label: String,
    #[prop(default = true)] activate_on_click: bool,
    #[prop(default = true)] activate_on_keyboard: bool,
    #[prop(default = true)] activate_on_drag: bool,
    #[prop(default = true)] drag_events_bubbling: bool,
    #[prop(default = true)] prevent_drop_on_document: bool,
    #[prop(optional)] enable_pointer_events: bool,
    #[prop(optional)] auto_focus: bool,
    #[prop(optional)] validator: Option<Callback<File, Option<FileError>>>,
    #[prop(optional)] on_drop: Option<Callback<Vec<File>>>,
    #[prop(optional)] on_drop_any: Option<Callback<DroppedFiles>>,
    #[prop(optional)] on_reject: Option<Callback<Vec<FileRejection>>>,
    #[prop(optional)] on_file_dialog_open: Option<Callback<()>>,
    #[prop(optional)] on_file_dialog_cancel: Option<Callback<()>>,
    #[prop(optional, into)] accept_color: String,
    #[prop(default="red".into(),into)] reject_color: String,
    #[prop(default="light".into(),into)] variant: String,
    #[prop(optional, into)] radius: String,
    #[prop(optional)] styles: Styles,
    children: Children,
) -> impl IntoView {
    let policy = StoredValue::new(DropPolicy {
        multiple,
        accept: accept.clone(),
        min_size,
        max_size,
        max_files,
        validator,
        controller,
        on_drop_any,
        on_drop,
        on_reject,
    });
    let status = RwSignal::new(DropzoneState::Idle);
    let count = StoredValue::new(0usize);
    let locked = move || disabled.get() || loading.get();
    let reset = move || {
        count.set_value(0);
        status.set(DropzoneState::Idle);
    };
    let should_handle = move |e: &DragEvent| {
        if locked() || !activate_on_drag {
            return None;
        }
        let data = e.data_transfer().filter(is_files)?;
        e.prevent_default();
        if !drag_events_bubbling {
            e.stop_propagation();
        }
        Some(data)
    };
    let handle_enter = move |e: DragEvent| {
        if let Some(data) = should_handle(&e) {
            count.update_value(|c| *c += 1);
            status.set(if policy.with_value(|p| p.valid_drag(&data)) {
                DropzoneState::Accept
            } else {
                DropzoneState::Reject
            });
        }
    };
    let pick = move || {
        if !locked() {
            if let Some(f) = on_file_dialog_open {
                f.run(());
            }
            controller.open();
        }
    };
    if prevent_drop_on_document {
        for kind in ["dragover", "drop"] {
            StoredValue::new_local(EventListener::new_with_options(
                &document(),
                kind,
                EventListenerOptions::enable_prevent_default(),
                move |e| {
                    if let Some(event) = e.dyn_ref::<DragEvent>()
                        && event.data_transfer().is_some_and(|d| is_files(&d))
                    {
                        e.prevent_default();
                        if kind == "drop" {
                            reset();
                        }
                    }
                },
            ));
        }
    }
    let theme = use_theme();
    let styles = styles.resolve("Dropzone");
    let mut vars = String::new();
    let radius = if radius.is_empty() {
        "var(--mantine-radius-default)".to_owned()
    } else {
        radius
    };
    set(&mut vars, "--dropzone-radius", &crate::radius(&radius));
    for (state, color) in [("accept", accept_color), ("reject", reject_color)] {
        let colors = theme.variant(&color, &variant, None);
        set(
            &mut vars,
            &format!("--dropzone-{state}-color"),
            &colors.color,
        );
        set(
            &mut vars,
            &format!("--dropzone-{state}-bg"),
            &colors.background,
        );
    }
    let attrs = (
        leptos::attr::role("presentation"),
        leptos::attr::tabindex(move || {
            if locked() || !activate_on_keyboard {
                None
            } else {
                Some(0)
            }
        }),
        leptos::attr::autofocus(auto_focus),
    );
    view! {<Provider value=status>
        <div class=styles.classes("root",&join(&["mantine-focus-auto",css::ROOT])) style=styles.css("root",&vars)
            data-variant=variant data-idle=move||flag(status.get()==DropzoneState::Idle)
            data-accept=move||flag(status.get()==DropzoneState::Accept) data-reject=move||flag(status.get()==DropzoneState::Reject)
            data-disabled=move||flag(disabled.get()) data-loading=move||flag(loading.get()) data-activate-on-click=flag(activate_on_click)
            on:click=move|e|if activate_on_click&&!e.default_prevented(){pick();}
            on:keydown=move|e|if activate_on_keyboard&&!locked()&&matches!(e.key().as_str(),"Enter"|" ")&&e.target()==e.current_target(){e.prevent_default();pick();}
            on:dragenter=handle_enter
            on:dragover=move|e|if let Some(data)=should_handle(&e){data.set_drop_effect("copy");}
            on:dragleave=move|e|{if !drag_events_bubbling{e.stop_propagation();}count.update_value(|c|*c=c.saturating_sub(1));if count.get_value()==0{reset();}}
            on:drop=move|e|{
                reset();
                if let Some(data)=should_handle(&e)&&let Some(list)=data.files(){policy.with_value(|p|p.process(list));}
            } {..attrs}>
            <LoadingOverlay visible=loading radius/>
            <input node_ref=controller.input accept=opt(accept) name=opt(name) multiple=multiple type="file" aria-label=aria_label
                disabled=locked style="border:0;display:block;height:0;margin:0;max-width:0;opacity:0;overflow:hidden;padding:0;width:0" tabindex="-1"
                on:click=move|e|{e.stop_propagation();event_target::<HtmlInputElement>(&e).set_value("");}
                on:cancel=move|_:web_sys::Event|if let Some(f)=on_file_dialog_cancel{f.run(())}
                on:change=move|e|{if let Some(files)=event_target::<HtmlInputElement>(&e).files(){policy.with_value(|p|p.process(files));}}/>
            <div class=styles.classes("inner",css::INNER) style=styles.css("inner","") data-enable-pointer-events=flag(enable_pointer_events)>{children()}</div>
        </div>
    </Provider>}
}

#[component]
pub fn DropzoneFullScreen(
    #[prop(default=true.into(),into)] active: Signal<bool>,
    #[prop(default = true)] within_portal: bool,
    #[prop(default = 9999)] z_index: i32,
    #[prop(optional, into)] accept: String,
    #[prop(optional)] min_size: f64,
    #[prop(default=f64::INFINITY)] max_size: f64,
    #[prop(optional)] max_files: usize,
    #[prop(default = true)] multiple: bool,
    #[prop(optional)] validator: Option<Callback<File, Option<FileError>>>,
    #[prop(optional)] on_drop_any: Option<Callback<DroppedFiles>>,
    #[prop(optional)] on_drop: Option<Callback<Vec<File>>>,
    #[prop(optional)] on_reject: Option<Callback<Vec<FileRejection>>>,
    #[prop(optional)] styles: Styles,
    children: ChildrenFn,
) -> impl IntoView {
    let depth = RwSignal::new(0usize);
    Effect::new(move |_| {
        depth.set(0);
        if !active.get() {
            return;
        }
        for kind in ["dragenter", "dragleave", "drop", "dragend"] {
            StoredValue::new_local(EventListener::new(&document(), kind, move |e| {
                let e = e.unchecked_ref::<DragEvent>();
                match kind {
                    "dragenter" if e.data_transfer().is_some_and(|d| is_files(&d)) => {
                        depth.update(|n| *n += 1)
                    }
                    "dragleave" => depth.update(|n| *n = n.saturating_sub(1)),
                    "drop" | "dragend" => depth.set(0),
                    _ => {}
                }
            }));
        }
    });
    let visible = move || active.get() && depth.get() > 0;
    let drop = Callback::new(move |files| {
        if let Some(f) = on_drop {
            f.run(files)
        }
    });
    let reject = Callback::new(move |files| {
        if let Some(f) = on_reject {
            f.run(files)
        }
    });
    let any = Callback::new(move |files| {
        depth.set(0);
        if let Some(f) = on_drop_any {
            f.run(files)
        }
    });
    let validate = Callback::new(move |file| validator.and_then(|f| f.run(file)));
    let inner = styles
        .clone()
        .class("root", styles.classes("root", css::DROPZONE));
    view! {<OptionalPortal within_portal>
        {let children=children.clone();
         view!{<div class=styles.classes("fullScreen",css::FULL_SCREEN) style=styles.css("fullScreen",&format!("z-index:{z_index}"))
             style:opacity=move||if visible(){"1"}else{"0"} style:pointer-events=move||if visible(){"all"}else{"none"}
             aria-hidden=move||(!visible()).to_string()>
            <Dropzone activate_on_click=false activate_on_keyboard=false disabled=Signal::derive(move||!active.get()) accept=accept.clone()
                on_drop=drop on_reject=reject on_drop_any=any validator=validate min_size max_size max_files multiple styles=inner.clone()>
                {children()}
            </Dropzone>
         </div>}}
    </OptionalPortal>}
}
