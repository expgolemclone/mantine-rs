use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn UsersTable() -> impl IntoView {
    let users = [
        (
            "assets/avatar-1.png",
            "Robert Wolfkisser",
            "Engineer",
            "rob_wolf@gmail.com",
            "+44 (452) 886 09 12",
        ),
        (
            "assets/avatar-7.png",
            "Jill Jailbreaker",
            "Engineer",
            "jj@breaker.com",
            "+44 (934) 777 12 76",
        ),
        (
            "assets/avatar-2.png",
            "Henry Silkeater",
            "Designer",
            "henry@silkeater.io",
            "+44 (901) 384 88 34",
        ),
        (
            "assets/avatar-3.png",
            "Bill Horsefighter",
            "Designer",
            "bhorsefighter@gmail.com",
            "+44 (667) 341 45 22",
        ),
        (
            "assets/avatar-10.png",
            "Jeremy Footviewer",
            "Manager",
            "jeremy@foot.dev",
            "+44 (881) 245 65 65",
        ),
    ];
    view! {
        <TableScrollContainer min_width="800">
            <Table vertical_spacing="sm">
                <TableThead>
                    <TableTr>
                        <TableTh>"Employee"</TableTh>
                        <TableTh>"Job title"</TableTh>
                        <TableTh>"Email"</TableTh>
                        <TableTh>"Phone"</TableTh>
                        <TableTh attr:style="position:relative">
                            <VisuallyHidden>"Actions"</VisuallyHidden>
                        </TableTh>
                    </TableTr>
                </TableThead>
                <TableTbody>
                    {users
                        .into_iter()
                        .map(|(avatar, name, job, email, phone)| {
                            view! {
                                <TableTr>
                                    <TableTd>
                                        <Group gap="sm">
                                            <Avatar size="30" src=avatar radius="30" alt="" />
                                            <Text font_size="sm" weight="500">
                                                {name}
                                            </Text>
                                        </Group>
                                    </TableTd>
                                    <TableTd>
                                        <Badge
                                            color=match job {
                                                "Engineer" => "blue",
                                                "Manager" => "cyan",
                                                _ => "pink",
                                            }
                                            variant="light"
                                        >
                                            {job}
                                        </Badge>
                                    </TableTd>
                                    <TableTd>
                                        <Anchor href=format!("mailto:{email}") size="sm">
                                            {email}
                                        </Anchor>
                                    </TableTd>
                                    <TableTd>
                                        <Text font_size="sm">{phone}</Text>
                                    </TableTd>
                                    <TableTd>
                                        <Group gap="0" justify="flex-end">
                                            <ActionIcon
                                                variant="subtle"
                                                color="gray"
                                                attr:aria-label="Edit user"
                                            >
                                                <Icon
                                                    icon=tb::TbPencilOutline
                                                    width="16"
                                                    height="16"
                                                    style="stroke-width:1.5;"
                                                />
                                            </ActionIcon>
                                            <ActionIcon
                                                variant="subtle"
                                                color="red"
                                                attr:aria-label="Delete user"
                                            >
                                                <Icon
                                                    icon=tb::TbTrashOutline
                                                    width="16"
                                                    height="16"
                                                    style="stroke-width:1.5;"
                                                />
                                            </ActionIcon>
                                        </Group>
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
