use leptos::prelude::*;
use mantine::*;

#[component]
pub fn FaqSimple() -> impl IntoView {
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
        <Container size="sm" styles=Styles::default().class("root", "faq-simple-wrapper")>
            <Title styles=Styles::default()
                .class("root", "faq-simple-title")
                .style("root", "text-align:center")>"Frequently Asked Questions"</Title>
            <Accordion
                variant="separated"
                styles=Styles::default().class("item", "faq-simple-item")
            >
                {questions
                    .into_iter()
                    .map(|(value, question)| {
                        view! {
                            <AccordionItem value=value>
                                <AccordionControl>{question}</AccordionControl>
                                <AccordionPanel>{answer}</AccordionPanel>
                            </AccordionItem>
                        }
                    })
                    .collect_view()}
            </Accordion>
        </Container>
    }
}
