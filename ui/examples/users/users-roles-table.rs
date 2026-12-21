use leptos::prelude::*;
use mantine::*;

#[component]
pub fn UsersRolesTable() -> impl IntoView {
    let users = [
        (
            "assets/avatar-9.png",
            "Robert Wolfkisser",
            "rob_wolf@gmail.com",
            "Collaborator",
            "2 days ago",
            true,
        ),
        (
            "assets/avatar-6.png",
            "Jill Jailbreaker",
            "jj@breaker.com",
            "Collaborator",
            "6 days ago",
            true,
        ),
        (
            "assets/avatar-10.png",
            "Henry Silkeater",
            "henry@silkeater.io",
            "Contractor",
            "2 days ago",
            false,
        ),
        (
            "assets/avatar-2.png",
            "Bill Horsefighter",
            "bhorsefighter@gmail.com",
            "Contractor",
            "5 days ago",
            true,
        ),
        (
            "assets/avatar-3.png",
            "Jeremy Footviewer",
            "jeremy@foot.dev",
            "Manager",
            "3 days ago",
            false,
        ),
    ];
    view! {
        <TableScrollContainer min_width="800">
            <Table vertical_spacing="sm">
                <TableThead>
                    <TableTr>
                        <TableTh>"Employee"</TableTh>
                        <TableTh>"Role"</TableTh>
                        <TableTh>"Last active"</TableTh>
                        <TableTh>"Status"</TableTh>
                    </TableTr>
                </TableThead>
                <TableTbody>
                    {users
                        .into_iter()
                        .map(|(avatar, name, email, role, last_active, active)| {
                            view! {
                                <TableTr>
                                    <TableTd>
                                        <Group gap="sm">
                                            <Avatar size="40" src=avatar radius="40" alt="" />
                                            <div>
                                                <Text font_size="sm" weight="500">
                                                    {name}
                                                </Text>
                                                <Text font_size="xs" color="dimmed">
                                                    {email}
                                                </Text>
                                            </div>
                                        </Group>
                                    </TableTd>
                                    <TableTd>
                                        <Select
                                            data=choices(["Manager", "Collaborator", "Contractor"])
                                            default_value=role.to_owned()
                                            variant="unstyled"
                                            allow_deselect=false
                                            aria_label="Role"
                                        />
                                    </TableTd>
                                    <TableTd>{last_active}</TableTd>
                                    <TableTd>
                                        <Badge
                                            color=if active { "blue" } else { "gray" }
                                            full_width=true
                                            variant="light"
                                        >
                                            {if active { "Active" } else { "Disabled" }}
                                        </Badge>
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
