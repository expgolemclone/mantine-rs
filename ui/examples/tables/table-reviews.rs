use leptos::prelude::*;
use mantine::*;

#[component]
pub fn TableReviews() -> impl IntoView {
    let books = [
        ("Foundation", 1951, "Isaac Asimov", 2223, 259),
        ("Frankenstein", 1818, "Mary Shelley", 5677, 1265),
        ("Solaris", 1961, "Stanislaw Lem", 3487, 1845),
        ("Dune", 1965, "Frank Herbert", 8576, 663),
        (
            "The Left Hand of Darkness",
            1969,
            "Ursula K. Le Guin",
            6631,
            993,
        ),
        ("A Scanner Darkly", 1977, "Philip K Dick", 8124, 1847),
    ];
    let format = NumberFormat {
        thousands_separator: Some(','),
        ..Default::default()
    };
    view! {
        <TableScrollContainer min_width="800">
            <Table vertical_spacing="xs">
                <TableThead>
                    <TableTr>
                        <TableTh>"Book title"</TableTh>
                        <TableTh>"Year"</TableTh>
                        <TableTh>"Author"</TableTh>
                        <TableTh>"Reviews"</TableTh>
                        <TableTh>"Reviews distribution"</TableTh>
                    </TableTr>
                </TableThead>
                <TableTbody>
                    {books
                        .into_iter()
                        .map(|(title, year, author, positive, negative)| {
                            let total = positive + negative;
                            let positive = 100.0 * positive as f64 / total as f64;
                            let negative = 100.0 - positive;
                            let count = format.format(total as f64);
                            view! {
                                <TableTr>
                                    <TableTd>
                                        <Anchor href="#" font_size="sm">
                                            {title}
                                        </Anchor>
                                    </TableTd>
                                    <TableTd>{year}</TableTd>
                                    <TableTd>
                                        <Anchor href="#" font_size="sm">
                                            {author}
                                        </Anchor>
                                    </TableTd>
                                    <TableTd>{count}</TableTd>
                                    <TableTd>
                                        <Group justify="space-between">
                                            <Text
                                                font_size="xs"
                                                color="light-dark(var(--mantine-color-teal-9), var(--mantine-color-teal-text))"
                                                weight="700"
                                            >
                                                {format!("{positive:.0}%")}
                                            </Text>
                                            <Text
                                                font_size="xs"
                                                color="light-dark(var(--mantine-color-red-9), var(--mantine-color-red-text))"
                                                weight="700"
                                            >
                                                {format!("{negative:.0}%")}
                                            </Text>
                                        </Group>
                                        <ProgressRoot>
                                            <ProgressSection
                                                value=positive
                                                color="teal"
                                                styles=Styles::default()
                                                    .class("section", "table-reviews-progress-section")
                                                aria_label="Positive reviews"
                                            />
                                            <ProgressSection
                                                value=negative
                                                color="red"
                                                styles=Styles::default()
                                                    .class("section", "table-reviews-progress-section")
                                                aria_label="Negative reviews"
                                            />
                                        </ProgressRoot>
                                    </TableTd>
                                </TableTr>
                            }
                        })
                        .collect_view()}
                </TableTbody>
            </Table>
        </TableScrollContainer>
    }
}
