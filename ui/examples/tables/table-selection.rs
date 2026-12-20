use leptos::prelude::*;
use mantine::*;

#[component]
pub fn TableSelection() -> impl IntoView {
    let employees = [
        (
            "assets/avatar-1.png",
            "Robert Wolfkisser",
            "rob_wolf@gmail.com",
            "Engineer",
        ),
        (
            "assets/avatar-7.png",
            "Jill Jailbreaker",
            "jj@breaker.com",
            "Engineer",
        ),
        (
            "assets/avatar-2.png",
            "Henry Silkeater",
            "henry@silkeater.io",
            "Designer",
        ),
        (
            "assets/avatar-3.png",
            "Bill Horsefighter",
            "bhorsefighter@gmail.com",
            "Designer",
        ),
        (
            "assets/avatar-10.png",
            "Jeremy Footviewer",
            "jeremy@foot.dev",
            "Manager",
        ),
    ];
    let rows = std::array::from_fn::<_, 5, _>(|index| RwSignal::new(index == 0));
    let all = RwSignal::new(false);
    let partial = Signal::derive(move || {
        rows.iter().any(|row| row.get()) && !rows.iter().all(|row| row.get())
    });
    let toggle_all = Callback::new(move |checked| {
        for row in rows {
            row.set(checked);
        }
    });
    let update = Callback::new(move |_| all.set(rows.iter().all(|row| row.get_untracked())));
    view! {
        <TableScrollContainer min_width="800">
            <Table
                vertical_spacing="sm"
                styles=Styles::default().class("tr", "table-selection-row")
            >
                <TableThead>
                    <TableTr>
                        <TableTh attr:style="width:40px">
                            <Checkbox
                                checked=all
                                indeterminate=partial
                                on_change=toggle_all
                                aria_label="Select all rows"
                            />
                        </TableTh>
                        <TableTh>"User"</TableTh>
                        <TableTh>"Email"</TableTh>
                        <TableTh>"Job"</TableTh>
                    </TableTr>
                </TableThead>
                <TableTbody>
                    {employees
                        .into_iter()
                        .zip(rows)
                        .map(|((avatar, name, email, job), checked)| {
                            view! {
                                <TableTr attr:data-selected=move || checked.get().then_some("")>
                                    <TableTd>
                                        <Checkbox
                                            checked=checked
                                            on_change=update
                                            aria_label=format!("Select {name}")
                                        />
                                    </TableTd>
                                    <TableTd>
                                        <Group gap="sm">
                                            <Avatar size="26" src=avatar radius="26" alt="" />
                                            <Text size="sm" weight="500">
                                                {name}
                                            </Text>
                                        </Group>
                                    </TableTd>
                                    <TableTd>{email}</TableTd>
                                    <TableTd>{job}</TableTd>
                                </TableTr>
                            }
                        })
                        .collect_view()}
                </TableTbody>
            </Table>
        </TableScrollContainer>
    }
}
