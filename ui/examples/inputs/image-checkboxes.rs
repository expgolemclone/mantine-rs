use leptos::prelude::*;
use mantine::*;

#[component]
pub fn ImageCheckboxes() -> impl IntoView {
    let items = [
        ("Sun and sea", "Beach vacation", "assets/sea.png"),
        ("Sightseeing", "City trips", "assets/city.png"),
        ("Mountains", "Hiking vacation", "assets/mountain.png"),
        ("Snow and ice", "Winter vacation", "assets/winter.png"),
    ];
    view! {
        <SimpleGrid breakpoints=vec![
            (768, 2),
            (992, 4),
        ]>
            {items
                .into_iter()
                .map(|(description, title, image)| {
                    let checked = RwSignal::new(false);
                    view! {
                        <label
                            class="image-checkboxes-button"
                            data-checked=move || checked.get().then_some("")
                        >
                            <Image src=image.to_owned() alt=title width="40" height="40" />
                            <div class="image-checkboxes-body">
                                <Text
                                    color="dimmed"
                                    size="xs"
                                    styles=Styles::default()
                                        .style("root", "line-height:1;margin-bottom:5px")
                                >
                                    {description}
                                </Text>
                                <Text
                                    weight="500"
                                    size="sm"
                                    styles=Styles::default().style("root", "line-height:1")
                                >
                                    {title}
                                </Text>
                            </div>
                            <Checkbox
                                checked=checked
                                aria_label=title
                                styles=Styles::default().style("input", "cursor:pointer")
                            />
                        </label>
                    }
                })
                .collect_view()}
        </SimpleGrid>
    }
}
