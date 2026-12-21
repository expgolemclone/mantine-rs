use leptos::prelude::*;
use mantine::*;

#[component]
pub fn CookiesBanner() -> impl IntoView {
    let open = RwSignal::new(true);
    let preferences = RwSignal::new(false);
    let analytics = RwSignal::new(false);
    view! {
        <Show
            when=move || open.get()
            fallback=move || {
                view! {
                    <Button variant="subtle" on:click=move |_| open.set(true)>
                        "Show cookie banner"
                    </Button>
                }
            }
        >
            <Paper with_border=true padding="lg" radius="md" shadow="md">
                <Flex
                    justify="space-between"
                    align="center"
                    styles=Styles::default()
                        .style("root", "margin-bottom:var(--mantine-spacing-xs)")
                >
                    <Text font_size="md" weight="500">
                        "Allow cookies"
                    </Text>
                    <CloseButton
                        styles=Styles::default().style("root", "margin-right:-9px;margin-top:-9px")
                        attr:aria-label="Close cookie banner"
                        on:click=move |_| open.set(false)
                    />
                </Flex>
                <Text color="dimmed" font_size="xs">
                    "So the deal is, we want to spy on you. We would like to know what did you have for today's breakfast, where do you live, how much do you earn and like 50 other things. To view our landing page you will have to accept all cookies. That's all, and remember that we are watching..."
                </Text>
                <Show when=move || preferences.get()>
                    <Switch
                        checked=analytics
                        label="Analytics cookies"
                        styles=Styles::default().style("root", "margin-top:12px")
                    />
                </Show>
                <Flex
                    justify="flex-end"
                    gap="md"
                    wrap="wrap"
                    styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
                >
                    <Button
                        variant="default"
                        size="xs"
                        on:click=move |_| preferences.update(|v| *v = !*v)
                    >
                        "Cookies preferences"
                    </Button>
                    <Button
                        variant="outline"
                        size="xs"
                        on:click=move |_| {
                            if !preferences.get_untracked() {
                                analytics.set(true);
                            }
                            open.set(false);
                        }
                    >
                        {move || if preferences.get() { "Save settings" } else { "Accept all" }}
                    </Button>
                </Flex>
            </Paper>
        </Show>
    }
}
