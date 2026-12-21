use leptos::prelude::*;
use mantine::*;

#[component]
pub fn EmailBanner() -> impl IntoView {
    view! {
        <div class="email-banner-wrapper">
            <div class="email-banner-body">
                <Title styles=Styles::default()
                    .class("root", "email-banner-title")>"Wait a minute..."</Title>
                <Text
                    weight="500"
                    font_size="lg"
                    styles=Styles::default().style("root", "margin-bottom:5px")
                >
                    "Subscribe to our newsletter!"
                </Text>
                <Text font_size="sm" color="dimmed">
                    "You will never miss important product updates, latest news and community QA sessions. Our newsletter is once a week, every Sunday."
                </Text>
                <div class="email-banner-controls">
                    <TextInput
                        placeholder="Your email"
                        aria_label="Your email"
                        styles=Styles::default()
                            .class("input", "email-banner-input")
                            .class("root", "email-banner-input-wrapper")
                        radius="md"
                        size="md"
                    />
                    <Button
                        styles=Styles::default().class("root", "email-banner-control")
                        radius="md"
                        size="md"
                    >
                        "Subscribe"
                    </Button>
                </div>
            </div>
            <Image
                src=String::from("assets/email-banner.svg")
                styles=Styles::default().class("root", "email-banner-image")
                alt=""
            />
        </div>
    }
}
