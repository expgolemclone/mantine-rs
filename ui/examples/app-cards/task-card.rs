use crate::logo::MantineLogo;
use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn TaskCard() -> impl IntoView {
    view! {
        <Card with_border=true padding="lg" radius="md">
            <Group justify="space-between">
                <MantineLogo mark=true style="height:32px;width:32px" />
                <Badge>"12 days left"</Badge>
            </Group>
            <Text
                font_size="lg"
                weight="500"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                "5.3 minor release (September 2022)"
            </Text>
            <Text font_size="sm" color="dimmed" styles=Styles::default().style("root", "margin-top:5px")>
                "Form context management, Switch, Grid and Indicator components improvements, new hook and 10+ other changes"
            </Text>
            <Text
                color="dimmed"
                font_size="sm"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                "Tasks completed: "
                <Text span=true weight="500" color="bright">
                    "23/36"
                </Text>
            </Text>
            <Progress
                value=23.0 / 36.0 * 100.0
                styles=Styles::default().style("root", "margin-top:5px")
                aria_label="Task completion"
            />
            <Group
                justify="space-between"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                <AvatarGroup spacing="sm">
                    <Avatar src="assets/avatar-2.png" radius="xl" alt="Avatar 1" />
                    <Avatar src="assets/avatar-4.png" radius="xl" alt="Avatar 2" />
                    <Avatar src="assets/avatar-7.png" radius="xl" alt="Avatar 3" />
                    <Avatar radius="xl" alt="More users">
                        "+5"
                    </Avatar>
                </AvatarGroup>
                <ActionIcon variant="default" size="lg" radius="md" attr:aria-label="Upload">
                    <Icon
                        icon=tb::TbUploadOutline
                        width="18"
                        height="18"
                        style="stroke-width:1.5;"
                    />
                </ActionIcon>
            </Group>
        </Card>
    }
}
