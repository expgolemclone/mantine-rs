use super::{Category, Example, SITE, icon, write};
use icondata_tb::*;
use maud::{PreEscaped, html};
use std::{fs, io::Write, path::Path};
use syntect::{
    html::{ClassStyle, ClassedHTMLGenerator},
    parsing::SyntaxSet,
    util::LinesWithEndings,
};
use zip::{ZipWriter, write::SimpleFileOptions};

pub struct Sources {
    syntax: SyntaxSet,
    assets: Vec<String>,
}

impl Sources {
    pub fn new() -> Self {
        let mut assets: Vec<_> = fs::read_dir("ui/public/assets")
            .unwrap()
            .map(|file| format!("assets/{}", file.unwrap().file_name().to_str().unwrap()))
            .collect();
        assets.sort();
        Self {
            syntax: SyntaxSet::load_defaults_newlines(),
            assets,
        }
    }

    fn highlight(&self, name: &str, contents: &str) -> PreEscaped<String> {
        let extension = name.rsplit('.').next().unwrap();
        let Some(syntax) = self.syntax.find_syntax_by_extension(extension) else {
            return html! { (contents) };
        };
        let mut generator = ClassedHTMLGenerator::new_with_class_style(
            syntax,
            &self.syntax,
            ClassStyle::SpacedPrefixed { prefix: "hl-" },
        );
        for line in LinesWithEndings::from(contents) {
            generator
                .parse_html_for_line_which_includes_newline(line)
                .unwrap();
        }
        PreEscaped(generator.finalize())
    }

    pub fn export(&mut self, c: &Category, e: &Example, id: &str) -> String {
        let path = Path::new("ui/examples").join(&c.id).join(id);
        let rust = fs::read_to_string(path.with_extension("rs")).unwrap();
        let css_file = path.with_extension("css");
        let css = if css_file.exists() {
            fs::read_to_string(css_file).unwrap()
        } else {
            String::new()
        };
        let mut files = vec![("src/example.rs", rust.as_str())];
        let mut modules = String::new();
        let mut project_css = css.clone();
        for (name, path, source, style) in [
            ("logo", "src/logo.rs", include_str!("logo.rs"), ""),
            (
                "sortable",
                "src/sortable.rs",
                include_str!("sortable.rs"),
                "",
            ),
            (
                "user_button",
                "src/user_button.rs",
                include_str!("../examples/users/user-button.rs"),
                include_str!("../examples/users/user-button.css"),
            ),
            (
                "navbar_links_group",
                "src/navbar_links_group.rs",
                include_str!("../examples/navbars/navbar-links-group.rs"),
                include_str!("../examples/navbars/navbar-links-group.css"),
            ),
        ] {
            if rust.contains(&format!("crate::{name}::")) {
                modules.push_str(&format!("mod {name};\n"));
                files.push((path, source));
                project_css.push_str(style);
            }
        }
        let outfit = project_css.contains("Outfit") || rust.contains("Outfit");
        if outfit {
            project_css.push_str("\n@font-face { font-family: Outfit; src: url(assets/outfit.woff2) format('woff2'); font-weight: 100 900; font-display: swap; }\n");
        }
        if !project_css.is_empty() {
            files.push(("src/example.css", &project_css));
        }
        let includes = |needle: &str| files.iter().any(|(_, src)| src.contains(needle));
        let assets = self
            .assets
            .iter()
            .filter(|a| includes(a))
            .collect::<Vec<_>>();
        let icons = includes("use leptos_icons");
        let mut manifest = format!(
            r#"[package]
name = "{id}"
version = "0.1.0"
edition = "2024"

[dependencies]
leptos = {{ version = "0.8", features = ["csr"] }}
"#
        );
        let mut styles = "mantine_styles::CORE".to_owned();
        match c.id.as_str() {
            "carousels" => {
                manifest.push_str("mantine = { version = \"0.1.0\", features = [\"carousel\"] }\n");
                styles.push_str(", mantine_styles::CAROUSEL");
            }
            "dropzones" => {
                manifest.push_str("mantine = { version = \"0.1.0\", features = [\"dropzone\"] }\n");
                styles.push_str(", mantine_styles::DROPZONE");
            }
            _ => manifest.push_str("mantine = \"0.1.0\"\n"),
        }
        if icons {
            manifest.push_str("leptos_icons = \"0.7\"\nicondata_tb = \"0.1\"\n");
        }
        if rust.contains("js_sys::") {
            manifest.push_str("js-sys = \"0.3\"\n");
        }
        let features: Vec<_> = [
            ("web_sys::File", "File"),
            ("web_sys::HtmlElement", "HtmlElement"),
            (".location()", "Location"),
        ]
        .into_iter()
        .filter_map(|(usage, feature)| includes(usage).then_some(feature))
        .collect();
        if !features.is_empty() {
            manifest.push_str(&format!(
                "web-sys = {{ version = \"0.3\", features = {features:?} }}\n"
            ));
        }
        manifest.push_str("\n[build-dependencies]\nmantine-styles = \"0.1.0\"\n");
        let main = format!(
            r#"use leptos::prelude::*;
use mantine::{{ColorScheme, MantineProvider, Theme}};

mod example;
{modules}
fn main() {{
    leptos::mount::mount_to_body(|| view! {{
        <style>{{include_str!(concat!(env!("OUT_DIR"), "/mantine.css"))}}</style>
        <MantineProvider color_scheme=ColorScheme::Auto theme=Theme {{
            default_radius: "sm".into(),
            ..Default::default()
        }}>
            <example::{} />
        </MantineProvider>
    }});
}}
"#,
            e.name
        );
        let custom_css = if project_css.is_empty() {
            ""
        } else {
            ", include_str!(\"src/example.css\")"
        };
        let build = format!(
            r#"use std::{{env, fs, path::PathBuf}};

fn main() {{
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let css = [{styles}{custom_css}].join("\n");
    fs::write(dir.join("mantine.css"), css).unwrap();
}}
"#
        );
        let index = html! {
            (maud::DOCTYPE)
            html lang="en" {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1";
                    title { (e.title) }
                    link rel="icon" href="data:,";
                    link data-trunk rel="rust";
                    @if !assets.is_empty() || outfit { link data-trunk rel="copy-dir" href="assets"; }
                }
                body {}
            }
        }.into_string();
        files.extend([
            ("Cargo.toml", manifest.as_str()),
            ("src/main.rs", &main),
            ("build.rs", &build),
            ("index.html", &index),
        ]);
        let html = html! {
            div class="ui-source-bar" {
                div class="ui-files" role="group" aria-label="Source files" {
                    @for (i,(name,_)) in files.iter().enumerate() {
                        button type="button" data-file=(i) aria-pressed=(i==0) {
                            (name.trim_start_matches("src/"))
                        }
                    }
                }
                div class="ui-source-actions" {
                    button type="button" class="ui-icon-btn" data-copy aria-label="Copy code" title="Copy code" {
                        (icon(TbCopyOutline.data)) (icon(TbCheckOutline.data))
                    }
                    a class="ui-icon-btn" title="Download Leptos project" aria-label="Download Leptos project" href=(format!("download/{id}.zip")) download { (icon(TbDownloadOutline.data)) }
                }
            }
            @for (i,(name,source)) in files.iter().enumerate() {
                pre tabindex="0" aria-label=(name) data-source=(i) hidden[i!=0] { code { (self.highlight(name,source)) } }
            }
            @if !assets.is_empty() || outfit {
                div class="ui-assets" {
                    "Included assets:"
                    @if outfit { a href="outfit.woff2" download { "outfit.woff2" } }
                    @for file in &assets { a href=(file) download { (file.trim_start_matches("assets/")) } }
                }
            }
        };
        write(&format!("code/{id}/index.html"), html.into_string());
        let dir = Path::new(SITE).join("download");
        fs::create_dir_all(&dir).unwrap();
        let mut zip = ZipWriter::new(fs::File::create(dir.join(format!("{id}.zip"))).unwrap());
        let mut add = |name: &str, data: &[u8]| {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(data).unwrap();
        };
        for (name, src) in files {
            add(name, src.as_bytes());
        }
        if outfit {
            add(
                "assets/outfit.woff2",
                include_bytes!("../public/outfit.woff2"),
            );
            add(
                "LICENSE-OUTFIT",
                include_bytes!("../public/licenses/outfit.txt"),
            );
        }
        add("LICENSE", include_bytes!("../../LICENSE"));
        add("LICENSE-MANTINE", mantine_styles::LICENSE.as_bytes());
        add(
            "LICENSE-MANTINE-UI",
            include_bytes!("../public/licenses/mantine-ui.txt"),
        );
        if icons || css.contains("mask: url(assets/") {
            add(
                "LICENSE-TABLER",
                include_bytes!("../public/licenses/tabler.txt"),
            );
        }
        for file in assets {
            add(file, &fs::read(Path::new(SITE).join(file)).unwrap());
        }
        zip.finish().unwrap();
        css
    }
}
