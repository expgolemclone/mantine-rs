use leptos::prelude::*;
use mantine::*;

#[component]
pub fn AutocompleteLoading() -> impl IntoView {
    let loading = RwSignal::new(false);
    let data = RwSignal::new(Vec::<Choice>::new());
    let pending = StoredValue::new(None::<TimeoutHandle>);
    let cancel = move || {
        if let Some(handle) = pending.try_get_value().flatten() {
            handle.clear();
        }
    };
    on_cleanup(cancel);
    let change = Callback::new(move |value: String| {
        cancel();
        data.set(Vec::new());
        let suggest = !value.trim().is_empty() && !value.contains('@');
        loading.set(suggest);
        if suggest {
            let handle = set_timeout_with_handle(
                move || {
                    loading.set(false);
                    data.set(choices(
                        ["gmail.com", "outlook.com", "yahoo.com"]
                            .map(|domain| format!("{value}@{domain}")),
                    ));
                },
                std::time::Duration::from_secs(1),
            )
            .unwrap();
            pending.set_value(Some(handle));
        }
    });
    view! {
        <Autocomplete
            data=data
            on_change=change
            label="Async Autocomplete data"
            placeholder="Your email"
            right_section=move || {
                view! {
                    <Show when=move || loading.get()>
                        <Loader size="16" />
                    </Show>
                }
            }
        />
    }
}
