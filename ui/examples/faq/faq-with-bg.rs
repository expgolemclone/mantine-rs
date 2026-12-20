use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn FaqWithBg() -> impl IntoView {
    let questions = [
        ("reset-password", "How can I reset my password?"),
        ("another-account", "Can I create more than one account?"),
        (
            "newsletter",
            "How can I subscribe to the monthly newsletter?",
        ),
        (
            "credit-card",
            "Do you store credit card information securely?",
        ),
        ("payment", "What payment systems do you work with?"),
    ];
    let answer = "It can’t help but hear a pin drop from over half a mile away, so it lives deep in the mountains where there aren’t many people or Pokémon. It was born from sludge on the ocean floor. In a sterile environment, the germs within its body can’t multiply, and it dies. It has no eyeballs, so it can’t see. It checks its surroundings via the ultrasonic waves it emits from its mouth.";
    view! {
        <div class="faq-with-bg-wrapper">
            <Container size="sm">
                <Title styles=Styles::default()
                    .class("root", "faq-with-bg-title")
                    .style("root", "text-align:center")>"Frequently Asked Questions"</Title>
                <Accordion
                    variant="separated"
                    default_value=vec!["reset-password".into()]
                    chevron_size="26"
                    disable_chevron_rotation=true
                    styles=Styles::default()
                        .class("item", "faq-with-bg-item")
                        .style("control", "color:var(--mantine-color-black)")
                        .style("item", "border:0")
                >
                    {questions
                        .into_iter()
                        .map(|(value, question)| {
                            view! {
                                <AccordionItem value=value>
                                    <AccordionControl chevron=move || {
                                        view! {
                                            <ThemeIcon
                                                radius="xl"
                                                size="26"
                                                styles=Styles::default()
                                                    .class("root", "faq-with-bg-gradient")
                                            >
                                                <Icon
                                                    icon=tb::TbPlusOutline
                                                    width="18"
                                                    height="18"
                                                    style="stroke-width:1.5;"
                                                />
                                            </ThemeIcon>
                                        }
                                    }>{question}</AccordionControl>
                                    <AccordionPanel>{answer}</AccordionPanel>
                                </AccordionItem>
                            }
                        })
                        .collect_view()}
                </Accordion>
            </Container>
        </div>
    }
}
