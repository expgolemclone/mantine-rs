use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn HeroBullets() -> impl IntoView {
    view! {
        <Container size="md">
            <div class="hero-bullets-inner">
                <div class="hero-bullets-content">
                    <Title styles=Styles::default()
                        .class(
                            "root",
                            "hero-bullets-title",
                        )>
                        "A "<span class="hero-bullets-highlight">"modern"</span>" Rust "<br />
                        "component library"
                    </Title>
                    <Text
                        color="dimmed"
                        styles=Styles::default()
                            .style("root", "margin-top:var(--mantine-spacing-md)")
                    >
                        "Build accessible web applications in Rust with Mantine and Leptos. Combine date pickers, menus and data tables, then customize their colors, spacing and typography."
                    </Text>
                    <div style="margin-top:30px">
                        <List
                            spacing="sm"
                            size="sm"
                            icon=move || {
                                view! {
                                    <ThemeIcon size="20" radius="xl">
                                        <Icon
                                            icon=tb::TbCheckOutline
                                            width="12"
                                            height="12"
                                            style="stroke-width:1.5;"
                                        />
                                    </ThemeIcon>
                                }
                            }
                        >
                            <ListItem>
                                <b>"Built with Rust"</b>
                                " – catch mistakes in component props and event handlers at compile time"
                            </ListItem>
                            <ListItem>
                                <b>"Free and open source"</b>
                                " – all packages have an MIT license, you can use Mantine in any project"
                            </ListItem>
                            <ListItem>
                                <b>"No annoying focus ring"</b>
                                " – focus ring will appear only when you navigate with the keyboard"
                            </ListItem>
                        </List>
                    </div>
                    <Group styles=Styles::default().style("root", "margin-top:30px")>
                        <Button
                            radius="xl"
                            size="md"
                            styles=Styles::default().class("root", "hero-bullets-control")
                        >
                            "Get started"
                        </Button>
                        <Button
                            variant="default"
                            radius="xl"
                            size="md"
                            styles=Styles::default().class("root", "hero-bullets-control")
                        >
                            "Source code"
                        </Button>
                    </Group>
                </div>
                <Image
                    src=String::from("assets/hero-bullets.svg")
                    styles=Styles::default().class("root", "hero-bullets-image")
                    alt=""
                />
            </div>
        </Container>
    }
}
