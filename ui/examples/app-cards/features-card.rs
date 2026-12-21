use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn FeaturesCard() -> impl IntoView {
    let features = [
        ("4 passengers", tb::TbUsersOutline),
        ("100 km/h in 4 seconds", tb::TbGaugeOutline),
        ("Automatic gearbox", tb::TbManualGearboxOutline),
        ("Electric", tb::TbGasStationOutline),
    ];
    view! {
        <Card
            with_border=true
            radius="md"
            styles=Styles::default().class("root", "features-card-card")
        >
            <CardSection>
                <Image src=String::from("assets/car.png") alt="Tesla Model S" />
            </CardSection>
            <Group
                justify="space-between"
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                <div>
                    <Text weight="500">"Tesla Model S"</Text>
                    <Text font_size="xs" color="dimmed">
                        "Free recharge at any station"
                    </Text>
                </div>
                <Badge variant="outline">"25% off"</Badge>
            </Group>
            <CardSection attr:style="margin-top:var(--mantine-spacing-md)">
                <Text
                    font_size="sm"
                    color="dimmed"
                    styles=Styles::default().class("root", "features-card-label")
                >
                    "Basic configuration"
                </Text>
                <Group gap="8" styles=Styles::default().style("root", "margin-bottom:-8px")>
                    {features
                        .into_iter()
                        .map(|(label, icon)| {
                            view! {
                                <Center>
                                    <span class="features-card-icon">
                                        <Icon
                                            icon=icon
                                            width="16"
                                            height="16"
                                            style="stroke-width:1.5"
                                        />
                                    </span>
                                    <Text size="xs">{label}</Text>
                                </Center>
                            }
                        })
                        .collect_view()}
                </Group>
            </CardSection>
            <CardSection>
                <Group gap="30">
                    <div>
                        <Text
                            font_size="xl"
                            weight="700"
                            styles=Styles::default().style("root", "line-height:1")
                        >
                            "$168.00"
                        </Text>
                        <Text
                            font_size="sm"
                            color="dimmed"
                            weight="500"
                            styles=Styles::default().style("root", "line-height:1;margin-top:3px")
                        >
                            "per day"
                        </Text>
                    </div>
                    <Button radius="xl" styles=Styles::default().style("root", "flex:1")>
                        "Rent now"
                    </Button>
                </Group>
            </CardSection>
        </Card>
    }
}
