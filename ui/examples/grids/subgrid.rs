use leptos::prelude::*;
use mantine::*;

#[component]
pub fn Subgrid() -> impl IntoView {
    view! {
        <Container styles=Styles::default().style("root", "margin-block:var(--mantine-spacing-md)")>
            <SimpleGrid breakpoints=vec![
                (576, 4),
            ]>
                {[1, 2, 3, 1]
                    .into_iter()
                    .map(|rows| {
                        view! {
                            <Stack>
                                {(0..rows)
                                    .map(|_| {
                                        view! {
                                            <Skeleton
                                                height=format!(
                                                    "calc((360px - var(--mantine-spacing-md) * {}) / {rows})",
                                                    rows - 1,
                                                )
                                                radius="md"
                                                animate=false
                                            />
                                        }
                                    })
                                    .collect_view()}
                            </Stack>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </Container>
    }
}
