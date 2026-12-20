use leptos::prelude::*;
use mantine::*;

#[component]
pub fn CommentSimple() -> impl IntoView {
    view! {
        <div>
            <Group>
                <Avatar src="assets/avatar-1.png" alt="Jacob Warnhalter" radius="xl" />
                <div>
                    <Text size="sm">"Jacob Warnhalter"</Text>
                    <Text size="xs" color="dimmed">
                        "10 minutes ago"
                    </Text>
                </div>
            </Group>
            <Text
                size="sm"
                styles=Styles::default().style("root", "padding:var(--mantine-spacing-sm) 0 0 54px")
            >
                "This Pokémon likes to lick its palms that are sweetened by being soaked in honey. Teddiursa concocts its own honey by blending fruits and pollen collected by Beedrill. Blastoise has water spouts that protrude from its shell. The water spouts are very accurate."
            </Text>
        </div>
    }
}
