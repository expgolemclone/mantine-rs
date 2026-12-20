use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ImageActionBanner() -> impl IntoView {
    view! {
        <Card radius="md" styles=Styles::default().class("root", "image-action-banner-card")>
            <Overlay
                styles=Styles::default().class("root", "image-action-banner-overlay")
                opacity=0.55
                z_index=0
            />
            <div class="image-action-banner-content">
                <Text
                    size="lg"
                    weight="700"
                    styles=Styles::default().class("root", "image-action-banner-title")
                >
                    "Plan & save"
                </Text>
                <Text
                    size="sm"
                    styles=Styles::default().class("root", "image-action-banner-description")
                >
                    "Save up to 25% at Fifth Season Hotels in Europe, the Middle East, Africa and Asia Pacific"
                </Text>
                <Button
                    styles=Styles::default().class("root", "image-action-banner-action")
                    variant="white"
                    color="dark"
                    size="xs"
                >
                    "Book now"
                </Button>
            </div>
        </Card>
    }
}
