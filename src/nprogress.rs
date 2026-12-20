use crate::{OptionalPortal, Progress, Styles, classes::navigation_progress as css};
use leptos::prelude::*;
use std::time::Duration;

#[derive(Clone, Copy)]
pub struct NprogressStore {
    pub progress: RwSignal<f64>,
    pub mounted: RwSignal<bool>,
    running: RwSignal<bool>,
    step: StoredValue<f64>,
    interval: StoredValue<u64>,
    generation: StoredValue<u64>,
}
impl Default for NprogressStore {
    fn default() -> Self {
        Self {
            progress: RwSignal::new(0.),
            mounted: RwSignal::new(false),
            running: RwSignal::new(false),
            step: StoredValue::new(1.),
            interval: StoredValue::new(500),
            generation: StoredValue::new(0),
        }
    }
}
pub fn create_nprogress() -> NprogressStore {
    NprogressStore::default()
}
pub fn use_nprogress() -> NprogressStore {
    expect_context()
}

pub fn interval_progress_value(current: f64) -> f64 {
    let add = if current <= 20. {
        10.
    } else if current <= 50. {
        4.
    } else if current <= 80. {
        2.
    } else if current <= 99. {
        1.
    } else {
        0.
    };
    (current + add).clamp(0., 100.)
}
impl NprogressStore {
    fn advance(self) {
        self.progress
            .update(|value| *value = interval_progress_value(*value));
        self.mounted.set(true);
    }
    fn later(self, ms: u64, f: impl FnOnce(Self) + 'static) {
        let key = self.generation.get_value();
        set_timeout(
            move || {
                if self.generation.try_get_value() == Some(key) {
                    f(self)
                }
            },
            Duration::from_millis(ms),
        );
    }
    pub fn start(self) {
        self.cleanup();
        self.advance();
        self.running.set(true);
    }
    pub fn stop(self) {
        self.running.set(false);
    }
    pub fn set(self, value: f64) {
        self.generation.update_value(|n| *n += 1);
        self.progress.set(value.clamp(0., 100.));
        self.mounted.set(true);
    }
    pub fn increment(self) {
        let value = (self.progress.get_untracked() + self.step.get_value()).min(100.);
        self.set(value);
        if value == 100. || value == 0. {
            self.mounted.set(false);
            self.later(self.interval.get_value() + 50, Self::reset);
        }
    }
    pub fn decrement(self) {
        self.progress
            .update(|v| *v = (*v - self.step.get_value()).max(0.));
    }
    pub fn complete(self) {
        self.cleanup();
        self.progress.set(100.);
        self.later(50, |s| s.mounted.set(false));
        self.later(self.interval.get_value() + 50, |s| s.progress.set(0.));
    }
    pub fn cleanup(self) {
        self.generation.update_value(|n| *n += 1);
        self.stop();
    }
    pub fn reset(self) {
        self.cleanup();
        self.progress.set(0.);
        self.mounted.set(false);
    }
}

#[component]
pub fn NavigationProgress(
    #[prop(optional)] store: Option<NprogressStore>,
    #[prop(optional)] initial_progress: f64,
    #[prop(default = 500)] step_interval: u64,
    #[prop(default = 1.)] step: f64,
    #[prop(default="3".into(),into)] size: String,
    #[prop(optional, into)] color: String,
    #[prop(default = 9999)] z_index: i32,
    #[prop(default = true)] within_portal: bool,
    #[prop(optional)] styles: Styles,
) -> impl IntoView {
    let store = store.or_else(use_context).unwrap_or_default();
    if !store.mounted.get_untracked() {
        store.progress.set(initial_progress.clamp(0., 100.));
    }
    store.interval.set_value(step_interval);
    store.step.set_value(step);
    Effect::new(move |_| {
        if store.running.get()
            && let Ok(handle) = set_interval_with_handle(
                move || store.advance(),
                Duration::from_millis(step_interval.max(1)),
            )
        {
            on_cleanup(move || handle.clear());
        }
    });
    on_cleanup(move || {
        if !store.progress.is_disposed() {
            store.reset();
        }
    });
    let styles = styles.resolve("NavigationProgress");
    let styles = Styles::default()
        .class("root", styles.classes("root", css::ROOT))
        .class("section", styles.classes("section", css::SECTION))
        .style(
            "root",
            styles.css("root", &format!("--nprogress-z-index:{z_index};")),
        )
        .style("section", styles.css("section", ""));
    view! {<OptionalPortal within_portal>
        <Progress value=store.progress color=color.clone() size=size.clone() radius="0" styles=styles.clone()
            attr:data-mounted=move||crate::theme::flag(store.mounted.get())/>
    </OptionalPortal>}
}
