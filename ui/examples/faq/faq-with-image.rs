use leptos::prelude::*;
use mantine::*;

#[component]
pub fn FaqWithImage() -> impl IntoView {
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
    ];
    let answer = "It can’t help but hear a pin drop from over half a mile away, so it lives deep in the mountains where there aren’t many people or Pokémon.";
    view! {
        <div class="faq-with-image-wrapper">
            <Container size="lg">
                <SimpleGrid spacing="50" breakpoints=vec![(992, 2)]>
                    <Image
                        src=String::from("assets/faq-with-image.svg")
                        alt="Frequently Asked Questions"
                    />
                    <div>
                        <Title
                            order=2
                            styles=Styles::default().class("root", "faq-with-image-title")
                        >
                            "Frequently Asked Questions"
                        </Title>
                        <Accordion
                            variant="separated"
                            default_value=vec!["reset-password".into()]
                            styles=Styles::default().class("item", "faq-with-image-item")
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
                    </div>
                </SimpleGrid>
            </Container>
        </div>
    }
}
