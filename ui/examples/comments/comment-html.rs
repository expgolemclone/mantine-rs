use leptos::prelude::*;
use mantine::*;

#[component]
pub fn CommentHtml() -> impl IntoView {
    view! {
        <Paper
            with_border=true
            radius="md"
            styles=Styles::default().class("root", "comment-html-comment")
        >
            <Group>
                <Avatar src="assets/avatar-2.png" alt="Jacob Warnhalter" radius="xl" />
                <div>
                    <Text font_size="sm">"Jacob Warnhalter"</Text>
                    <Text font_size="xs" color="dimmed">
                        "10 minutes ago"
                    </Text>
                </div>
            </Group>
            <Typography styles=Styles::default().class("root", "comment-html-body")>
                <div class="comment-html-content">
                    <p>
                        "I use "
                        <a href="https://heroku.com/" rel="noopener noreferrer" target="_blank">
                            "Heroku"
                        </a>" to host my Node.js application, but MongoDB add-on appears to be too "
                        <strong>"expensive"</strong>". I consider switching to "
                        <a
                            href="https://www.digitalocean.com/"
                            rel="noopener noreferrer"
                            target="_blank"
                        >
                            "Digital Ocean"
                        </a>" VPS to save some cash."
                    </p>
                </div>
            </Typography>
        </Paper>
    }
}
