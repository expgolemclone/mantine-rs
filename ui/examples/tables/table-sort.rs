use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn TableSort() -> impl IntoView {
    let employees = [
        [
            "Athena Weissnat",
            "Elouise.Prohaska@yahoo.com",
            "Little - Rippin",
        ],
        [
            "Deangelo Runolfsson",
            "Kadin_Trantow87@yahoo.com",
            "Greenfelder - Krajcik",
        ],
        ["Danny Carter", "Marina3@hotmail.com", "Kohler and Sons"],
        [
            "Trace Tremblay PhD",
            "Antonina.Pouros@yahoo.com",
            "Crona, Aufderhar and Senger",
        ],
        ["Derek Dibbert", "Abagail29@hotmail.com", "Gottlieb LLC"],
        [
            "Viola Bernhard",
            "Jamie23@hotmail.com",
            "Funk, Rohan and Kreiger",
        ],
        ["Austin Jacobi", "Genesis42@yahoo.com", "Botsford - Corwin"],
        [
            "Hershel Mosciski",
            "Idella.Stehr28@yahoo.com",
            "Okuneva, Farrell and Kilback",
        ],
        ["Mylene Ebert", "Hildegard17@hotmail.com", "Kirlin and Sons"],
        [
            "Lou Trantow",
            "Hillard.Barrows1@hotmail.com",
            "Parisian - Lemke",
        ],
        [
            "Dariana Weimann",
            "Colleen80@gmail.com",
            "Schowalter - Donnelly",
        ],
        [
            "Dr. Christy Herman",
            "Lilyan98@gmail.com",
            "VonRueden - Labadie",
        ],
        [
            "Katelin Schuster",
            "Erich_Brekke76@gmail.com",
            "Jacobson - Smitham",
        ],
        ["Melyna Macejkovic", "Kylee4@yahoo.com", "Schuster LLC"],
        [
            "Pinkie Rice",
            "Fiona.Kutch@hotmail.com",
            "Wolf, Trantow and Zulauf",
        ],
        ["Brain Kreiger", "Rico98@hotmail.com", "Lueilwitz Group"],
    ];
    let search = RwSignal::new(String::new());
    let sort = RwSignal::new(None::<(usize, bool)>);
    let filtered = move || {
        let query = search.get().trim().to_lowercase();
        let mut rows = employees
            .into_iter()
            .filter(|row| {
                row.iter()
                    .any(|value| value.to_lowercase().contains(&query))
            })
            .collect::<Vec<_>>();
        if let Some((column, reverse)) = sort.get() {
            rows.sort_by_cached_key(|row| row[column].to_lowercase());
            if reverse {
                rows.reverse();
            }
        }
        rows
    };
    view! {
        <ScrollArea>
            <TextInput
                placeholder="Search by any field"
                aria_label="Search by any field"
                styles=Styles::default().style("root", "margin-bottom:var(--mantine-spacing-md)")
                left_section=move || {
                    view! {
                        <Icon
                            icon=tb::TbSearchOutline
                            width="16"
                            height="16"
                            style="stroke-width:1.5;"
                        />
                    }
                }
                value=search
            />
            <Table
                horizontal_spacing="md"
                vertical_spacing="xs"
                layout="fixed"
                styles=Styles::default()
                    .class("thead", "table-sort-head")
                    .class("th", "table-sort-th")
                    .style("table", "min-width:700px")
            >
                <TableThead>
                    <TableTr>
                        {["Name", "Email", "Company"]
                            .into_iter()
                            .enumerate()
                            .map(|(column, title)| {
                                let direction = move || {
                                    sort.get()
                                        .filter(|(i, _)| *i == column)
                                        .map(|(_, reverse)| reverse)
                                };
                                let icon = Signal::derive(move || match direction() {
                                    Some(true) => tb::TbChevronUpOutline,
                                    Some(false) => tb::TbChevronDownOutline,
                                    None => tb::TbSelectorOutline,
                                });
                                view! {
                                    <TableTh attr:aria-sort=move || match direction() {
                                        Some(true) => "descending",
                                        Some(false) => "ascending",
                                        None => "none",
                                    }>
                                        <UnstyledButton
                                            styles=Styles::default().class("root", "table-sort-control")
                                            on:click=move |_| {
                                                sort.set(Some((column, direction() == Some(false))))
                                            }
                                        >
                                            <Group justify="space-between">
                                                <Text weight="500" font_size="sm">
                                                    {title}
                                                </Text>
                                                <Center styles=Styles::default()
                                                    .class("root", "table-sort-icon")>
                                                    <Icon
                                                        icon=icon
                                                        width="16"
                                                        height="16"
                                                        style="stroke-width:1.5"
                                                    />
                                                </Center>
                                            </Group>
                                        </UnstyledButton>
                                    </TableTh>
                                }
                            })
                            .collect_view()}
                    </TableTr>
                </TableThead>
                <TableTbody>
                    {move || {
                        let rows = filtered();
                        if rows.is_empty() {
                            view! {
                                <TableTr>
                                    <TableTd colspan=3>
                                        <Text
                                            weight="500"
                                            styles=Styles::default().style("root", "text-align:center")
                                        >
                                            "Nothing found"
                                        </Text>
                                    </TableTd>
                                </TableTr>
                            }
                                .into_any()
                        } else {
                            rows.into_iter()
                                .map(|[name, email, company]| {
                                    view! {
                                        <TableTr>
                                            <TableTd>{name}</TableTd>
                                            <TableTd>{email}</TableTd>
                                            <TableTd>{company}</TableTd>
                                        </TableTr>
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }
                    }}
                </TableTbody>
            </Table>
        </ScrollArea>
    }
}
