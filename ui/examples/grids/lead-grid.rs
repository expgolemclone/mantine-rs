use leptos::prelude::*;
use mantine::*;

#[component]
pub fn LeadGrid() -> impl IntoView {
    let primary = "300px";
    let secondary = format!("calc({primary} / 2 - var(--mantine-spacing-md) / 2)");
    view! {
        <Container styles=Styles::default().style("root", "margin-block:var(--mantine-spacing-md)")>
            <SimpleGrid breakpoints=vec![(768, 2)] spacing="md">
                <Skeleton height=primary radius="md" animate=false />
                <Grid gap="md">
                    {[12, 6, 6]
                        .into_iter()
                        .map(|span| {
                            let height = secondary.clone();
                            view! {
                                <GridCol span=span>
                                    <Skeleton height=height radius="md" animate=false />
                                </GridCol>
                            }
                        })
                        .collect_view()}
                </Grid>
            </SimpleGrid>
        </Container>
    }
}
