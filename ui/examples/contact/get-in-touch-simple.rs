use leptos::prelude::*;
use mantine::*;

#[component]
pub fn GetInTouchSimple() -> impl IntoView {
    let submitted = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let subject = RwSignal::new(String::new());
    let error = move |field: RwSignal<String>, message: &'static str, valid: fn(&str) -> bool| {
        Signal::derive(move || {
            if submitted.get() && !valid(field.get().trim()) {
                message.to_owned()
            } else {
                String::new()
            }
        })
    };
    let email_error = error(email, "Enter a valid email address", |e| {
        e.split_once('@').is_some_and(|(a, b)| {
            !a.is_empty() && !b.is_empty() && !b.contains('@') && !e.contains(char::is_whitespace)
        })
    });
    view! {
        <form on:submit=move |ev| {
            ev.prevent_default();
            submitted.set(true);
        }>
            <Title
                order=2
                size="h1"
                styles=Styles::default()
                    .style(
                        "root",
                        "font-family:Outfit,var(--mantine-font-family);font-weight:900;text-align:center",
                    )
            >
                "Get in touch"
            </Title>
            <SimpleGrid
                breakpoints=vec![(768, 2)]
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xl)")
            >
                <TextInput
                    label="Name"
                    name="name"
                    placeholder="Your name"
                    variant="filled"
                    value=name
                    error=error(name, "Enter at least two characters", |s| s.chars().count() >= 2)
                />
                <TextInput
                    label="Email"
                    name="email"
                    placeholder="Your email"
                    variant="filled"
                    value=email
                    error=email_error
                />
            </SimpleGrid>
            <TextInput
                label="Subject"
                placeholder="Subject"
                name="subject"
                variant="filled"
                value=subject
                error=error(subject, "Enter a subject", |s| !s.is_empty())
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            />
            <Textarea
                label="Message"
                placeholder="Your message"
                rows=5
                autosize=true
                name="message"
                variant="filled"
                styles=Styles::default()
                    .style("root", "margin-top:var(--mantine-spacing-md)")
                    .style("input", "max-height:16em;overflow:auto")
            />
            <Flex
                justify="center"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-xl)")
            >
                <Button button_type="submit" size="md">
                    "Send message"
                </Button>
            </Flex>
        </form>
    }
}
