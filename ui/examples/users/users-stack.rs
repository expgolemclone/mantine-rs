use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn UsersStack() -> impl IntoView {
    let users = [
        (
            "assets/avatar-1.png",
            "Robert Wolfkisser",
            "Engineer",
            "rob_wolf@gmail.com",
            22,
        ),
        (
            "assets/avatar-5.png",
            "Jill Jailbreaker",
            "Engineer",
            "jj@breaker.com",
            45,
        ),
        (
            "assets/avatar-3.png",
            "Henry Silkeater",
            "Designer",
            "henry@silkeater.io",
            76,
        ),
        (
            "assets/avatar-3.png",
            "Bill Horsefighter",
            "Designer",
            "bhorsefighter@gmail.com",
            15,
        ),
        (
            "assets/avatar-2.png",
            "Jeremy Footviewer",
            "Manager",
            "jeremy@foot.dev",
            98,
        ),
    ];
    view! {
        <TableScrollContainer min_width="800">
            <Table vertical_spacing="md">
                <TableTbody>
                    {users
                        .into_iter()
                        .map(|(avatar, name, job, email, rate)| {
                            view! {
                                <TableTr>
                                    <TableTd>
                                        <Group gap="sm">
                                            <Avatar size="40" src=avatar radius="40" alt="" />
                                            <div>
                                                <Text font_size="sm" weight="500">
                                                    {name}
                                                </Text>
                                                <Text color="dimmed" font_size="xs">
                                                    {job}
                                                </Text>
                                            </div>
                                        </Group>
                                    </TableTd>
                                    <TableTd>
                                        <Text font_size="sm">{email}</Text>
                                        <Text font_size="xs" color="dimmed">
                                            "Email"
                                        </Text>
                                    </TableTd>
                                    <TableTd>
                                        <Text font_size="sm">{format!("${:.1} / hr", rate as f64)}</Text>
                                        <Text font_size="xs" color="dimmed">
                                            "Rate"
                                        </Text>
                                    </TableTd>
                                    <TableTd>
                                        <Group gap="0" justify="flex-end">
                                            <ActionIcon
                                                variant="subtle"
                                                color="gray"
                                                attr:aria-label="Edit"
                                            >
                                                <Icon
                                                    icon=tb::TbPencilOutline
                                                    width="16"
                                                    height="16"
                                                    style="stroke-width:1.5;"
                                                />
                                            </ActionIcon>
                                            <Menu with_arrow=true position="bottom-end" width="215">
                                                <MenuTarget>
                                                    <ActionIcon
                                                        variant="subtle"
                                                        color="gray"
                                                        attr:aria-label="Menu"
                                                    >
                                                        <Icon
                                                            icon=tb::TbDotsOutline
                                                            width="16"
                                                            height="16"
                                                            style="stroke-width:1.5;"
                                                        />
                                                    </ActionIcon>
                                                </MenuTarget>
                                                <MenuDropdown>
                                                    <MenuItem left_section=move || {
                                                        view! {
                                                            <Icon
                                                                icon=tb::TbMessagesOutline
                                                                width="16"
                                                                height="16"
                                                                style="stroke-width:1.5;"
                                                            />
                                                        }
                                                    }>"Send message"</MenuItem>
                                                    <MenuItem left_section=move || {
                                                        view! {
                                                            <Icon
                                                                icon=tb::TbNoteOutline
                                                                width="16"
                                                                height="16"
                                                                style="stroke-width:1.5;"
                                                            />
                                                        }
                                                    }>"Add note"</MenuItem>
                                                    <MenuItem left_section=move || {
                                                        view! {
                                                            <Icon
                                                                icon=tb::TbReportAnalyticsOutline
                                                                width="16"
                                                                height="16"
                                                                style="stroke-width:1.5;"
                                                            />
                                                        }
                                                    }>"Analytics"</MenuItem>
                                                    <MenuItem
                                                        color="red"
                                                        left_section=move || {
                                                            view! {
                                                                <Icon
                                                                    icon=tb::TbTrashOutline
                                                                    width="16"
                                                                    height="16"
                                                                    style="stroke-width:1.5;"
                                                                />
                                                            }
                                                        }
                                                    >
                                                        "Terminate contract"
                                                    </MenuItem>
                                                </MenuDropdown>
                                            </Menu>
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
