use leptos::prelude::*;
use mantine::*;

#[component]
pub fn GridAsymmetrical() -> impl IntoView {
    view! {
        <Container styles=Styles::default().style("root", "margin-block:var(--mantine-spacing-md)")>
            <Grid>
                {[4, 8, 8, 4, 3, 3, 6]
                    .into_iter()
                    .map(|span| {
                        view! {
                            <GridCol
                                span=span
                                styles=Styles::default().class("col", "grid-asymmetrical-column")
                            >
                                <Skeleton height="140" radius="md" animate=false />
                            </GridCol>
                        }
                    })
                    .collect_view()}
            </Grid>
        </Container>
    }
}
