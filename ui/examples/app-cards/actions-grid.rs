use icondata_tb as tb;
use leptos::prelude::*;
use leptos_icons::Icon;
use mantine::*;

#[component]
pub fn ActionsGrid() -> impl IntoView {
    let services = [
        ("Credit cards", tb::TbCreditCardOutline, "violet"),
        ("Banks nearby", tb::TbBuildingBankOutline, "indigo"),
        ("Transfers", tb::TbRepeatOutline, "blue"),
        ("Refunds", tb::TbReceiptRefundOutline, "green"),
        ("Receipts", tb::TbReceiptOutline, "teal"),
        ("Taxes", tb::TbReceiptTaxOutline, "cyan"),
        ("Reports", tb::TbReportOutline, "pink"),
        ("Payments", tb::TbCoinOutline, "red"),
        ("Cashback", tb::TbCashBanknoteOutline, "orange"),
    ];
    view! {
        <Card
            with_border=true
            radius="md"
            styles=Styles::default().class("root", "actions-grid-card")
        >
            <Group justify="space-between">
                <Text styles=Styles::default().class("root", "actions-grid-title")>"Services"</Text>
                <Anchor href="#" color="inherit" size="xs">
                    "+ 21 other services"
                </Anchor>
            </Group>
            <SimpleGrid
                cols=3
                styles=Styles::default().style("root", "margin-top:var(--mantine-spacing-md)")
            >
                {services
                    .into_iter()
                    .map(|(title, icon, color)| {
                        view! {
                            <UnstyledButton styles=Styles::default()
                                .class("root", "actions-grid-item")>
                                <Icon
                                    icon=icon
                                    width="32"
                                    height="32"
                                    style=format!(
                                        "stroke-width:1.5;color:var(--mantine-color-{color}-6)",
                                    )
                                />
                                <Text
                                    size="xs"
                                    styles=Styles::default().style("root", "margin-top:7px")
                                >
                                    {title}
                                </Text>
                            </UnstyledButton>
                        }
                    })
                    .collect_view()}
            </SimpleGrid>
        </Card>
    }
}
