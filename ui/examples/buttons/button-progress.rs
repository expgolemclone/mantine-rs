use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ButtonProgress() -> impl IntoView {
    let progress = RwSignal::new(0u32);
    let done = RwSignal::new(false);
    let timer = StoredValue::new(None::<IntervalHandle>);
    let stop = move || {
        if let Some(handle) = timer.try_get_value().flatten() {
            handle.clear();
        }
    };
    on_cleanup(stop);
    let upload = move |_| {
        if done.get_untracked() {
            done.set(false);
            return;
        }
        if progress.get_untracked() != 0 {
            return;
        }
        progress.set(1);
        let handle = set_interval_with_handle(
            move || {
                if progress.get_untracked() == 100 {
                    stop();
                    done.set(true);
                    progress.set(0);
                } else {
                    progress.update(|p| *p += 1);
                }
            },
            std::time::Duration::from_millis(20),
        )
        .unwrap();
        timer.set_value(Some(handle));
    };
    view! {
        <Button
            full_width=true
            styles=Styles::default().class("root", "button-progress-button")
            on:click=upload
            attr:data-done=move || done.get().then_some("")
            radius="md"
        >
            <span class="button-progress-label">
                {move || {
                    if done.get() {
                        "Files uploaded"
                    } else if progress.get() > 0 {
                        "Uploading files"
                    } else {
                        "Upload files"
                    }
                }}
            </span>
            <Show when=move || { progress.get() > 0 }>
                <Progress
                    value=Signal::derive(move || progress.get() as f64)
                    styles=Styles::default().class("root", "button-progress-progress")
                    color="rgba(165,216,255,.35)"
                    radius="sm"
                />
            </Show>
        </Button>
    }
}
