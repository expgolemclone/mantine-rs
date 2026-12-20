use crate::{Button, Group, Modal, theme::*};
use leptos::{context::Provider, prelude::*};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct ModalOptions {
    pub id: String,
    pub title: String,
    pub aria_label: String,
    pub content: Option<ViewFn>,
    pub centered: bool,
    pub full_screen: bool,
    pub with_close_button: bool,
    pub with_overlay: bool,
    pub close_on_escape: bool,
    pub close_on_click_outside: bool,
    pub size: String,
    pub radius: String,
    pub padding: String,
    pub z_index: i32,
    pub duration: u64,
    pub styles: Styles,
    pub on_close: Option<Callback<()>>,
}
impl Default for ModalOptions {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            aria_label: String::new(),
            content: None,
            centered: false,
            full_screen: false,
            with_close_button: true,
            with_overlay: true,
            close_on_escape: true,
            close_on_click_outside: true,
            size: String::new(),
            radius: String::new(),
            padding: String::new(),
            z_index: 201,
            duration: 200,
            styles: Styles::default(),
            on_close: None,
        }
    }
}
impl ModalOptions {
    pub fn new(title: impl Into<String>, content: impl Into<ViewFn>) -> Self {
        Self {
            title: title.into(),
            content: Some(content.into()),
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug)]
pub struct ConfirmLabels {
    pub confirm: String,
    pub cancel: String,
}
impl Default for ConfirmLabels {
    fn default() -> Self {
        Self {
            confirm: "Confirm".into(),
            cancel: "Cancel".into(),
        }
    }
}
#[derive(Clone)]
pub struct ConfirmOptions {
    pub labels: Option<ConfirmLabels>,
    pub confirm_color: String,
    pub cancel_color: String,
    pub close_on_confirm: bool,
    pub close_on_cancel: bool,
    pub on_confirm: Option<Callback<()>>,
    pub on_cancel: Option<Callback<()>>,
    pub confirm_disabled: Signal<bool>,
    pub cancel_disabled: Signal<bool>,
}
impl Default for ConfirmOptions {
    fn default() -> Self {
        Self {
            labels: None,
            confirm_color: String::new(),
            cancel_color: String::new(),
            close_on_confirm: true,
            close_on_cancel: true,
            on_confirm: None,
            on_cancel: None,
            confirm_disabled: false.into(),
            cancel_disabled: false.into(),
        }
    }
}

#[derive(Clone)]
pub struct ContextModal {
    pub id: String,
    pub props: Value,
    pub store: ModalsStore,
}
pub type ContextModals = BTreeMap<String, Callback<ContextModal, AnyView>>;

#[derive(Clone)]
enum ModalKind {
    Content,
    Confirm(ConfirmOptions),
    Context { kind: String, props: Value },
}
#[derive(Clone)]
struct Entry {
    options: ModalOptions,
    kind: ModalKind,
    version: u64,
}
impl Entry {
    fn close(&self, cancel: bool) {
        if cancel
            && let ModalKind::Confirm(ref confirm) = self.kind
            && let Some(f) = confirm.on_cancel
        {
            f.run(());
        }
        if let Some(f) = self.options.on_close {
            f.run(());
        }
    }
}

#[derive(Clone, Copy)]
pub struct ModalsStore {
    stack: RwSignal<Vec<Entry>>,
    sequence: StoredValue<u64>,
}
impl Default for ModalsStore {
    fn default() -> Self {
        Self {
            stack: RwSignal::new(Vec::new()),
            sequence: StoredValue::new(0),
        }
    }
}
pub fn use_modals() -> ModalsStore {
    expect_context()
}
impl ModalsStore {
    pub fn current(self) -> Option<String> {
        self.stack.with(|s| s.last().map(|v| v.options.id.clone()))
    }
    pub fn ids(self) -> Vec<String> {
        self.stack
            .with(|s| s.iter().map(|v| v.options.id.clone()).collect())
    }
    fn push(self, mut options: ModalOptions, kind: ModalKind) -> String {
        if options.id.is_empty() {
            options.id = id("modal");
        }
        let id = options.id.clone();
        if !self
            .stack
            .with_untracked(|s| s.iter().any(|v| v.options.id == id))
        {
            self.sequence.update_value(|v| *v += 1);
            self.stack.update(|s| {
                s.push(Entry {
                    options,
                    kind,
                    version: self.sequence.get_value(),
                })
            });
        }
        id
    }
    pub fn open(self, options: ModalOptions) -> String {
        self.push(options, ModalKind::Content)
    }
    pub fn open_confirm(self, options: ModalOptions, confirm: ConfirmOptions) -> String {
        self.push(options, ModalKind::Confirm(confirm))
    }
    pub fn open_context(
        self,
        kind: impl Into<String>,
        options: ModalOptions,
        props: Value,
    ) -> String {
        self.push(
            options,
            ModalKind::Context {
                kind: kind.into(),
                props,
            },
        )
    }
    pub fn update(self, id: &str, edit: impl FnOnce(&mut ModalOptions)) {
        self.edit(id, |entry| edit(&mut entry.options));
    }
    pub fn update_context(self, id: &str, edit: impl FnOnce(&mut Value)) {
        self.edit(id, |entry| {
            if let ModalKind::Context { ref mut props, .. } = entry.kind {
                edit(props)
            }
        });
    }
    pub fn update_confirm(self, id: &str, edit: impl FnOnce(&mut ConfirmOptions)) {
        self.edit(id, |entry| {
            if let ModalKind::Confirm(ref mut options) = entry.kind {
                edit(options)
            }
        });
    }
    fn edit(self, id: &str, apply: impl FnOnce(&mut Entry)) {
        self.stack.update(|s| {
            if let Some(entry) = s.iter_mut().find(|v| v.options.id == id) {
                apply(entry);
                entry.options.id = id.into();
                self.sequence.update_value(|v| *v += 1);
                entry.version = self.sequence.get_value();
            }
        })
    }
    pub fn close(self, id: &str) {
        self.remove(id, false);
    }
    pub fn cancel(self, id: &str) {
        self.remove(id, true);
    }
    fn remove(self, id: &str, cancel: bool) {
        let mut closing = None;
        self.stack.try_update(|s| {
            if let Some(i) = s.iter().position(|item| item.options.id == id) {
                closing = Some(s.remove(i));
            }
        });
        if let Some(item) = closing {
            item.close(cancel);
        }
    }
    pub fn close_all(self, cancel: bool) {
        let mut closing = Vec::new();
        self.stack.try_update(|s| std::mem::swap(s, &mut closing));
        for entry in closing.into_iter().rev() {
            entry.close(cancel);
        }
    }
    fn draw(self, registry: &ContextModals, labels: &ConfirmLabels) -> AnyView {
        let Some(entry) = self.stack.with_untracked(|s| s.last().cloned()) else {
            return ().into_any();
        };
        let ModalOptions {
            id,
            title,
            aria_label,
            content,
            centered,
            full_screen,
            with_close_button,
            with_overlay,
            close_on_escape,
            close_on_click_outside,
            size,
            radius,
            padding,
            z_index,
            duration,
            styles,
            ..
        } = entry.options;
        let id = StoredValue::new(id);
        let body = match entry.kind {
            ModalKind::Content => content.map(|v| v.run()).into_any(),
            ModalKind::Confirm(confirm) => {
                let labels = confirm.labels.unwrap_or_else(|| labels.clone());
                let margin = if content.is_none() {
                    "margin-top:var(--mantine-spacing-md)"
                } else {
                    ""
                };
                view!{
                    {content.map(|v|view!{<div style="margin-bottom:var(--mantine-spacing-md)">{v.run()}</div>})}
                    <Group justify="flex-end" styles=Styles::default().style("root",margin)>
                        <Button variant="default" color=confirm.cancel_color disabled=confirm.cancel_disabled on:click=move|_|{
                            let key=id.get_value();
                            if let Some(cb)=confirm.on_cancel{cb.run(());}
                            if confirm.close_on_cancel{self.close(&key);}
                        }>{labels.cancel}</Button>
                        <Button color=confirm.confirm_color disabled=confirm.confirm_disabled on:click=move|_|{
                            let key=id.get_value();
                            if let Some(cb)=confirm.on_confirm{cb.run(());}
                            if confirm.close_on_confirm{self.close(&key);}
                        }>{labels.confirm}</Button>
                    </Group>
                }.into_any()
            }
            ModalKind::Context { kind, props } => {
                let render = registry
                    .get(&kind)
                    .unwrap_or_else(|| panic!("Unregistered context modal: {kind}"));
                render.run(ContextModal {
                    id: id.get_value(),
                    props,
                    store: self,
                })
            }
        };
        view!{<Modal opened=true title aria_label centered full_screen with_close_button with_overlay
            close_on_escape close_on_click_outside size radius padding z_index duration styles
            on_close=Callback::new(move|_|self.cancel(&id.get_value()))>{body}</Modal>}.into_any()
    }
}

#[component]
pub fn ModalsProvider(
    #[prop(optional)] store: ModalsStore,
    #[prop(optional)] modals: ContextModals,
    #[prop(optional)] labels: ConfirmLabels,
    children: Children,
) -> impl IntoView {
    let current = Memo::new(move |_| store.stack.with(|s| s.last().map(|item| item.version)));
    view! {<Provider value=store>
        {move||current.get().map(|_|store.draw(&modals,&labels))}
        {children()}
    </Provider>}
}
