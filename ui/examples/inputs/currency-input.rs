use leptos::prelude::*;
use mantine::*;

#[component]
pub fn CurrencyInput() -> impl IntoView {
    let currencies = [
        ("eur", "🇪🇺 EUR"),
        ("usd", "🇺🇸 USD"),
        ("cad", "🇨🇦 CAD"),
        ("gbp", "🇬🇧 GBP"),
        ("aud", "🇦🇺 AUD"),
    ]
    .map(|(value, label)| Choice::new(value, label))
    .to_vec();
    view! {
        <TextInput
            input_type="number"
            placeholder="1000"
            label="Transfer amount"
            styles=Styles::default()
                .style(
                    "wrapper",
                    "--input-right-section-width:92px;--input-right-section-pointer-events:all",
                )
            right_section=move || {
                view! {
                    <NativeSelect
                        aria_label="Currency"
                        data=currencies
                        styles=Styles::default()
                            .style("wrapper", "--input-right-section-width:28px")
                            .class("input", "currency-input-select")
                    />
                }
            }
        />
    }
}
