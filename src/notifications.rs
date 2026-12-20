use crate::{Notification, OptionalPortal, classes::notifications as css, theme::*};
use leptos::prelude::*;
use std::{collections::HashSet, future::Future, time::Duration};
use web_sys::{Element, PointerEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NotificationPosition {
    TopCenter,
    TopLeft,
    TopRight,
    #[default]
    BottomRight,
    BottomLeft,
    BottomCenter,
}
impl NotificationPosition {
    const ALL: [Self; 6] = [
        Self::TopCenter,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomRight,
        Self::BottomLeft,
        Self::BottomCenter,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TopCenter => "top-center",
            Self::TopLeft => "top-left",
            Self::TopRight => "top-right",
            Self::BottomCenter => "bottom-center",
            Self::BottomLeft => "bottom-left",
            Self::BottomRight => "bottom-right",
        }
    }
}

#[derive(Clone)]
pub struct NotificationData {
    pub id: String,
    pub message: String,
    pub title: String,
    pub position: Option<NotificationPosition>,
    pub priority: i32,
    /// None inherits the container timeout. Zero keeps the item open.
    pub auto_close: Option<u64>,
    pub with_auto_close_progress: Option<bool>,
    pub allow_close: bool,
    pub with_close_button: bool,
    pub with_border: bool,
    pub loading: bool,
    pub color: String,
    pub radius: String,
    pub on_close: Option<Callback<()>>,
    pub on_open: Option<Callback<()>>,
    pub content: Option<ViewFn>,
    pub icon: Option<ViewFn>,
    pub styles: Styles,
}
impl Default for NotificationData {
    fn default() -> Self {
        Self {
            id: String::new(),
            message: String::new(),
            title: String::new(),
            position: None,
            priority: 0,
            auto_close: None,
            with_auto_close_progress: None,
            allow_close: true,
            with_close_button: true,
            with_border: false,
            loading: false,
            color: String::new(),
            radius: String::new(),
            on_close: None,
            on_open: None,
            content: None,
            icon: None,
            styles: Styles::default(),
        }
    }
}
impl NotificationData {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Self::default()
        }
    }
}
impl From<String> for NotificationData {
    fn from(s: String) -> Self {
        Self::new(s)
    }
}
impl From<&str> for NotificationData {
    fn from(s: &str) -> Self {
        Self::new(s)
    }
}

#[derive(Clone)]
struct Entry {
    data: NotificationData,
    sequence: u64,
    revision: u64,
}
#[derive(Clone, Copy)]
pub struct NotificationsStore {
    entries: RwSignal<Vec<Entry>>,
    sequence: StoredValue<u64>,
    limit: StoredValue<usize>,
    position: StoredValue<NotificationPosition>,
}
impl Default for NotificationsStore {
    fn default() -> Self {
        Self {
            entries: RwSignal::new(Vec::new()),
            sequence: StoredValue::new(0),
            limit: StoredValue::new(5),
            position: StoredValue::new(NotificationPosition::BottomRight),
        }
    }
}
pub fn create_notifications_store() -> NotificationsStore {
    NotificationsStore::default()
}
pub fn use_notifications() -> NotificationsStore {
    expect_context()
}
impl NotificationsStore {
    pub fn show(self, data: impl Into<NotificationData>) -> String {
        let mut data = data.into();
        if data.id.is_empty() {
            data.id = id("notification");
        }
        let id = data.id.clone();
        if !self
            .entries
            .with_untracked(|v| v.iter().any(|n| n.data.id == id))
        {
            self.sequence.update_value(|v| *v += 1);
            let sequence = self.sequence.get_value();
            self.entries.update(|items| {
                items.push(Entry {
                    data,
                    sequence,
                    revision: 0,
                })
            });
        }
        id
    }
    pub fn update(self, id: &str, apply: impl FnOnce(&mut NotificationData)) {
        self.entries.update(|items| {
            if let Some(item) = items.iter_mut().find(|i| i.data.id == id) {
                apply(&mut item.data);
                item.data.id = id.to_owned();
                item.revision += 1;
            }
        });
    }
    pub fn hide(self, id: &str) {
        let mut close = None;
        self.entries.try_update(|items| {
            if let Some(i) = items.iter().position(|item| item.data.id == id) {
                close = items.remove(i).data.on_close;
            }
        });
        if let Some(f) = close {
            f.run(());
        }
    }
    fn section(self, position: NotificationPosition, stacked: bool, queued: bool) -> Vec<Entry> {
        let default = self.position.get_value();
        let n = self.limit.get_value();
        self.entries.with(|items| {
            let mut items = items
                .iter()
                .filter(|e| e.data.position.unwrap_or(default) == position)
                .cloned()
                .collect::<Vec<_>>();
            items.sort_by(|a, b| {
                b.data
                    .priority
                    .cmp(&a.data.priority)
                    .then(a.sequence.cmp(&b.sequence))
            });
            if queued {
                items.drain(..n.min(items.len()));
            } else {
                items.truncate(n);
            }
            if stacked {
                items.sort_by(|a, b| {
                    b.data
                        .priority
                        .cmp(&a.data.priority)
                        .then(b.sequence.cmp(&a.sequence))
                });
            }
            items
        })
    }
    pub fn visible(self) -> Vec<NotificationData> {
        NotificationPosition::ALL
            .into_iter()
            .flat_map(|p| self.section(p, false, false))
            .map(|e| e.data)
            .collect()
    }
    pub fn queue(self) -> Vec<NotificationData> {
        NotificationPosition::ALL
            .into_iter()
            .flat_map(|p| self.section(p, false, true))
            .map(|e| e.data)
            .collect()
    }
    pub fn clean(self) {
        self.entries.set(Vec::new());
    }
    pub fn clean_queue(self) {
        let ids = untrack(|| self.visible())
            .into_iter()
            .map(|e| e.id)
            .collect::<HashSet<_>>();
        self.entries
            .update(|v| v.retain(|item| ids.contains(&item.data.id)));
    }
    pub async fn promise<T, E>(
        self,
        task: impl Future<Output = Result<T, E>>,
        mut loading: NotificationData,
        success: impl FnOnce(&T) -> NotificationData,
        error: impl FnOnce(&E) -> NotificationData,
    ) -> Result<T, E> {
        loading.loading = true;
        loading.auto_close = Some(0);
        let id = self.show(loading);
        let result = task.await;
        if !self.entries.is_disposed() {
            let mut data = match &result {
                Ok(value) => success(value),
                Err(e) => error(e),
            };
            data.id = id.clone();
            if self
                .entries
                .with_untracked(|n| n.iter().any(|v| v.data.id == id))
            {
                self.update(&id, |v| *v = data);
            } else {
                self.show(data);
            }
        }
        result
    }
}

#[derive(Clone, Copy)]
struct Settings {
    store: NotificationsStore,
    auto_close: u64,
    transition_duration: u64,
    max_height: f64,
    drag: bool,
    scroll: bool,
    pause_all: bool,
    stacked: bool,
    hovered: RwSignal<usize>,
    with_progress: bool,
    progress_position: &'static str,
    styles: StoredValue<Styles>,
}
#[derive(Clone, Copy)]
struct Section {
    settings: Settings,
    position: NotificationPosition,
    expanded: RwSignal<bool>,
    heights: RwSignal<std::collections::BTreeMap<u64, f64>>,
}
impl Section {
    fn offset(self, sequence: u64) -> (usize, f64) {
        let cfg = self.settings;
        let items = cfg.store.section(self.position, cfg.stacked, false);
        let mut y = 0.;
        let mut index = 0;
        for item in items {
            if item.sequence == sequence {
                break;
            }
            y += self
                .heights
                .with(|map| map.get(&item.sequence).copied().unwrap_or(80.))
                + 16.;
            index += 1;
        }
        if !self.expanded.get() {
            y = index.min(3) as f64 * 10.;
        }
        if self.position.as_str().starts_with("bottom") {
            y = -y;
        }
        (index, y)
    }
    fn draw(self, entry: Entry) -> AnyView {
        let cfg = self.settings;
        let store = cfg.store;
        let sequence = entry.sequence;
        let data = entry.data;
        let id = StoredValue::new(data.id.clone());
        let hovered = RwSignal::new(false);
        let focused = RwSignal::new(false);
        let down = RwSignal::new(None::<(i32, i32, f64)>);
        let dx = RwSignal::new(0.0f64);
        let exiting = RwSignal::new(false);
        let mounted = RwSignal::new(false);
        let node = NodeRef::<leptos::html::Div>::new();
        let direction = if self.position.as_str().ends_with("left") {
            -1.
        } else {
            1.
        };
        let hide = move || {
            if exiting.get_untracked() {
                return;
            }
            exiting.set(true);
            let name = id.get_value();
            if cfg.transition_duration == 0 {
                store.hide(&name);
            } else {
                set_timeout(
                    move || {
                        if !id.is_disposed() {
                            store.hide(&name);
                        }
                    },
                    Duration::from_millis(cfg.transition_duration),
                );
            }
        };
        let active = Memo::new(move |_| hovered.get() || focused.get() || down.get().is_some());
        Effect::new(move |prev: Option<bool>| {
            let next = active.get();
            if prev.unwrap_or(false) != next {
                cfg.hovered.update(|v| {
                    if next {
                        *v += 1
                    } else {
                        *v = v.saturating_sub(1)
                    }
                });
            }
            next
        });
        on_cleanup(move || {
            if active.try_get_untracked().unwrap_or(false) {
                cfg.hovered.try_update(|v| *v = v.saturating_sub(1));
            }
            self.heights.try_update(|map| {
                map.remove(&sequence);
            });
        });
        let offset = Memo::new(move |_| {
            if cfg.stacked {
                self.offset(sequence)
            } else {
                (0, 0.)
            }
        });
        let paused = Memo::new(move |_| {
            exiting.get()
                || active.get()
                || (cfg.pause_all && cfg.hovered.get() > 0)
                || cfg.stacked && !self.expanded.get() && offset.get().0 > 0
        });
        let timeout = data.auto_close.unwrap_or(cfg.auto_close);
        Effect::new(move |_| {
            if !paused.get()
                && timeout > 0
                && let Ok(timer) = set_timeout_with_handle(hide, Duration::from_millis(timeout))
            {
                on_cleanup(move || timer.clear());
            }
        });
        let on_open = data.on_open;
        Effect::new(move |_| {
            let Some(root) = node.get() else { return };
            if let Some(cb) = on_open {
                cb.run(());
            }
            request_animation_frame(move || {
                mounted.try_set(true);
            });
            if cfg.stacked {
                let el = root.clone();
                crate::dom::observe(&[&root], move || {
                    let h = el.offset_height() as f64;
                    if self.heights.with_untracked(|v| v.get(&sequence).copied()) != Some(h) {
                        self.heights.update(|v| {
                            v.insert(sequence, h);
                        });
                    }
                });
            }
        });
        let style = move || {
            let (index, y) = offset.get();
            let collapsed = cfg.stacked && !self.expanded.get();
            let scale = if collapsed {
                1. - index.min(3) as f64 * 0.03
            } else {
                1.
            };
            let hidden = exiting.get() || !mounted.get() || collapsed && index >= 4;
            let width = node
                .get()
                .map_or(440., |el| el.client_width().max(1) as f64);
            let shift = if hidden {
                (width + 32.)
                    * if dx.get() == 0. {
                        direction
                    } else {
                        dx.get().signum()
                    }
            } else {
                dx.get()
            };
            let opacity = if hidden {
                0.
            } else {
                (1. - dx.get().abs() / width).max(0.)
            };
            let duration = if down.get().is_some() {
                0
            } else {
                cfg.transition_duration
            };
            let mut vars = format!(
                "position:relative;touch-action:pan-y;max-height:{}px;transform:translate3d({shift}px,{y}px,0) scale({scale});opacity:{opacity};transition:transform {duration}ms ease,opacity {duration}ms ease;",
                cfg.max_height
            );
            if cfg.stacked {
                vars.push_str(&format!(
                    "grid-area:1/1;z-index:{};align-self:{};",
                    1000usize.saturating_sub(index),
                    if self.position.as_str().starts_with("bottom") {
                        "end"
                    } else {
                        "start"
                    }
                ));
                if collapsed && index > 0 {
                    vars.push_str("pointer-events:none;");
                }
            }
            vars
        };
        let can_close = data.allow_close;
        let wheel_token = StoredValue::new(0u32);
        let swipe = move |x: f64, speed: f64| {
            let width = node
                .get_untracked()
                .map_or(440., |el| el.client_width() as f64);
            if x.abs() > width * 0.35 || speed > 0.5 && x.abs() > 5. {
                hide();
            } else {
                dx.set(0.);
            }
        };
        let styles = cfg.styles.get_value();
        let progress = timeout > 0 && data.with_auto_close_progress.unwrap_or(cfg.with_progress);
        let progress_color = crate::color(&data.color);
        let content = data
            .content
            .map(|v| v.run())
            .unwrap_or_else(|| data.message.into_any());
        let close = Callback::new(move |_| hide());
        let closable = data.with_close_button && can_close;
        let notification = if let Some(icon) = data.icon {
            view!{<Notification title=data.title loading=data.loading icon=move||icon.run() with_border=data.with_border
                color=data.color radius=data.radius styles=data.styles with_close_button=closable on_close=close>{content}</Notification>}.into_any()
        } else {
            view!{<Notification title=data.title loading=data.loading with_border=data.with_border
                color=data.color radius=data.radius styles=data.styles with_close_button=closable on_close=close>{content}</Notification>}.into_any()
        };
        view!{<div node_ref=node class=styles.classes("notification",css::NOTIFICATION) data-notification-id=data.id style=style
            on:pointerenter=move|e|if e.pointer_type()!="touch"{hovered.set(true)}
            on:pointerleave=move|_|hovered.set(false)
            on:focusin=move|_|{focused.set(true);self.expanded.set(true);}
            on:focusout=move|_|focused.set(false)
            on:pointerdown=move|e:PointerEvent|{
                if !cfg.drag||!can_close||!e.is_primary()||e.button()!=0{return;}
                if event_target::<Element>(&e).closest("button,input,a,select,textarea").ok().flatten().is_some(){return;}
                if let Some(el)=node.get_untracked(){let _=el.set_pointer_capture(e.pointer_id());}
                down.set(Some((e.pointer_id(),e.client_x(),e.time_stamp())));
            }
            on:pointermove=move|e:PointerEvent|if let Some((key,start,_))=down.get_untracked()&&key==e.pointer_id(){dx.set((e.client_x()-start) as f64)}
            on:pointerup=move|e:PointerEvent|if let Some((key,start,t))=down.get_untracked()&&key==e.pointer_id(){
                down.set(None);let x=f64::from(e.client_x()-start);
                swipe(x,x.abs()/(e.time_stamp()-t).max(1.));
            }
            on:pointercancel=move|_|{down.set(None);dx.set(0.);}
            on:wheel=move|e:web_sys::WheelEvent|{
                if !cfg.scroll||!can_close||e.delta_x().abs()<=e.delta_y().abs(){return;}
                e.prevent_default();let shift=dx.get_untracked()-e.delta_x();dx.set(shift);
                let width=node.get_untracked().map_or(440.,|el|el.client_width() as f64);
                if shift.abs()>width*0.35{hide();return;}
                wheel_token.update_value(|n|*n+=1);
                let k=wheel_token.get_value();
                set_timeout(move||if wheel_token.try_get_value()==Some(k){dx.set(0.)},Duration::from_millis(150));
            }>
            {notification}
            {progress.then(||{
                let mut vars=format!("--notifications-progress-duration:{timeout}ms;");
                set(&mut vars,"--notification-color",if progress_color.is_empty(){"var(--mantine-primary-color-filled)"}else{&progress_color});
                let class=styles.classes("progress",css::PROGRESS);
                let css=styles.css("progress",&vars);
                move||(!paused.get()).then(||view!{<div class=class.clone() aria-hidden="true" data-position=cfg.progress_position style=css.clone()></div>})
            })}
        </div>}.into_any()
    }
}
#[component]
pub fn Notifications(
    #[prop(optional)] store: Option<NotificationsStore>,
    #[prop(optional)] position: NotificationPosition,
    #[prop(default = 4000)] auto_close: u64,
    #[prop(default = 250)] transition_duration: u64,
    #[prop(default = true)] allow_drag_dismiss: bool,
    #[prop(default = true)] allow_scroll_dismiss: bool,
    #[prop(default = 440.)] container_width: f64,
    #[prop(default = 200.)] notification_max_height: f64,
    #[prop(default = 5)] limit: usize,
    #[prop(default = 400)] z_index: i32,
    #[prop(default = true)] within_portal: bool,
    #[prop(default = "all")] pause_reset_on_hover: &'static str,
    #[prop(default = "default")] layout: &'static str,
    #[prop(optional)] with_auto_close_progress: bool,
    #[prop(default = "bottom")] auto_close_progress_position: &'static str,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let store = store.or_else(use_context).unwrap_or_default();
    store.position.set_value(position);
    store.limit.set_value(limit.max(1));
    let styles = styles.resolve("Notifications");
    let cfg = Settings {
        store,
        auto_close,
        transition_duration,
        max_height: notification_max_height,
        drag: allow_drag_dismiss,
        scroll: allow_scroll_dismiss,
        pause_all: pause_reset_on_hover == "all",
        stacked: layout == "stacked",
        hovered: RwSignal::new(0),
        with_progress: with_auto_close_progress,
        progress_position: auto_close_progress_position,
        styles: StoredValue::new(styles.clone()),
    };
    let vars = styles.css(
        "root",
        &format!(
            "--notifications-z-index:{z_index};--notifications-container-width:{};",
            rem(container_width)
        ),
    );
    view! {<OptionalPortal within_portal>
        {NotificationPosition::ALL.into_iter().map(|position|{
            let expanded=RwSignal::new(false);
            let section=Section{settings:cfg,position,expanded,heights:RwSignal::new(Default::default())};
            let pos=position.as_str();
            let class=styles.classes("root",&join(&[css::ROOT,if pos.ends_with("right"){"width-before-scroll-bar"}else{""}]));
            view!{<div class=class style=vars.clone() data-position=pos data-layout=layout
                on:pointerenter=move|_|expanded.set(true) on:pointerleave=move|_|expanded.set(false)
                on:focusout=move|_|expanded.set(false)>
                <div><For each=move||store.section(position,cfg.stacked,false) key=|item| (item.sequence,item.revision)
                    children=move|item|section.draw(item)/></div>
            </div>}
        }).collect_view()}
    </OptionalPortal>}
}
