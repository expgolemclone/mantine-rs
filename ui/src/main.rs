use icondata_tb::*;
use maud::{DOCTYPE, Markup, PreEscaped, html};
use serde::Deserialize;
use serde_json::json;
use std::{env, fs, path::Path, process::Command};
use wasm_bindgen_cli_support::Bindgen;

include!("slug.rs");
mod source;

const REPO: &str = "https://github.com/expgolemclone/mantine-rs";
const DOCS: &str = "https://docs.rs/mantine/latest/mantine/";
const UPSTREAM: &str = "https://ui.mantine.dev";
const SITE: &str = "target/site";
const PUBLIC_URL: &str = "https://expgolemclone.github.io/mantine-rs/";

#[derive(Deserialize)]
struct Group {
    title: String,
    categories: Vec<Category>,
}

#[derive(Deserialize)]
struct Category {
    id: String,
    title: String,
    examples: Vec<Example>,
}

#[derive(Deserialize)]
struct Example {
    name: String,
    title: String,
    width: Option<u16>,
    #[serde(default)]
    dimmed: bool,
    #[serde(default)]
    responsive: bool,
}

fn icon(paths: &str) -> Markup {
    html! {
        svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor"
            stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"
            aria-hidden="true" { (PreEscaped(paths)) }
    }
}

fn header() -> Markup {
    html! {
        header class="ui-header" {
            div class="ui-container ui-bar" {
                a class="ui-brand" href="./" aria-label="Mantine UI for Rust home" {
                    img src="mantine.svg" width="34" height="34" alt="";
                    span { "Mantine UI" }
                    span class="ui-rust" { "Rust" }
                }
                nav aria-label="Site navigation" {
                    button type="button" class="ui-search-open" aria-label="Search components" aria-haspopup="dialog" {
                        (icon(TbSearchOutline.data)) span { "Search components" } kbd { "Ctrl K" }
                    }
                    a href=(DOCS) class="ui-icon-btn ui-docs" title="Rust API documentation" aria-label="Rust API documentation" { (icon(TbBookOutline.data)) }
                    a href=(REPO) class="ui-icon-btn" title="GitHub repository" aria-label="GitHub repository" { (icon(TbBrandGithubOutline.data)) }
                    div class="ui-appearance" {
                        button type="button" class="ui-icon-btn" id="theme" aria-label="Color scheme" title="Color scheme" aria-expanded="false" aria-controls="themes" {
                            (icon(TbSunOutline.data)) (icon(TbMoonOutline.data))
                        }
                        div id="themes" role="group" aria-label="Color scheme" hidden {
                            @for (key, name, paths) in [
                                ("light", "Light", TbSunOutline.data), ("dark", "Dark", TbMoonOutline.data),
                                ("auto", "System", TbDeviceDesktopOutline.data)
                            ] {
                                button type="button" data-scheme=(key) { (icon(paths)) (name) (icon(TbCheckOutline.data)) }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn dialogs() -> Markup {
    html! {
        dialog id="search-dialog" class="ui-dialog" aria-label="Search components" {
            div class="ui-search-field" {
                (icon(TbSearchOutline.data))
                input type="search" autocomplete="off" autofocus
                    role="combobox" aria-autocomplete="list" aria-expanded="true"
                    aria-label="Search components" aria-controls="results" placeholder="Search components and categories...";
                button type="button" class="ui-icon-btn" data-dismiss aria-label="Close search" { (icon(TbXOutline.data)) }
            }
            div id="results" role="listbox" aria-label="Search results" {}
            div class="ui-search-help" { kbd { "↑" } kbd { "↓" } " Navigate " kbd { "Enter" } " Open " kbd { "Esc" } " Close" }
        }
        dialog id="start-dialog" class="ui-dialog" aria-labelledby="start-title" {
            div class="ui-dialog-title" {
                h2 id="start-title" { "Get started with Mantine" }
                button type="button" class="ui-icon-btn" data-dismiss aria-label="Close" { (icon(TbXOutline.data)) }
            }
            div class="ui-start-body" {
                p { "Open a component, switch to Code and download a complete Leptos project. Each project includes its Rust source, styles and assets." }
                a class="ui-action ui-main-action" href="download/button-copy.zip" download { (icon(TbDownloadOutline.data)) "Download starter project" }
                h3 { "Run the project" }
                p { "Unzip the project and run these commands in its directory." }
                pre { code { "rustup target add wasm32-unknown-unknown\ncargo install --locked trunk\ntrunk serve --open" } }
                h3 { "Already using Leptos 0.8?" }
                pre { code { "cargo add mantine\ncargo add --build mantine-styles" } }
                p { "Use the Cargo.toml and build.rs tabs for each example’s dependencies and CSS setup." }
                div class="ui-start-links" {
                    a href=(DOCS) { "Component API" (icon(TbExternalLinkOutline.data)) }
                    a href="https://docs.rs/mantine-styles/latest/mantine_styles/" { "Styles API" (icon(TbExternalLinkOutline.data)) }
                }
            }
        }
    }
}

fn footer() -> Markup {
    html! {
        footer class="ui-footer" {
            div class="ui-container" {
                span { "An unofficial Rust port of " a href=(UPSTREAM) { "Mantine UI" } "." }
                nav aria-label="Resources" {
                    a href="https://crates.io/crates/mantine" { "crates.io" }
                    a href=(DOCS) { "docs.rs" }
                    a href=(REPO) { "GitHub" }
                    a href="licenses/" { "Licenses" }
                }
            }
        }
    }
}

fn write_page(path: &str, title: &str, description: &str, kind: &str, body: Markup) {
    let title = format!("{title} · Mantine UI for Rust");
    let base = match path {
        "404.html" => PUBLIC_URL.to_owned(),
        "index.html" => "./".to_owned(),
        _ => "../".repeat(path.matches('/').count()),
    };
    let page = html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                base href=(base);
                title { (title) }
                @if path == "404.html" {
                    meta name="robots" content="noindex";
                } @else {
                    @let url = format!("{PUBLIC_URL}{}", path.trim_end_matches("index.html"));
                    link rel="canonical" href=(url);
                    meta property="og:url" content=(url);
                }
                meta name="description" content=(description);
                meta property="og:title" content=(title);
                meta property="og:description" content=(description);
                meta property="og:type" content="website";
                meta name="color-scheme" content="light dark";
                link rel="icon" type="image/svg+xml" href="mantine.svg";
                link rel="preload" href="outfit.woff2" as="font" type="font/woff2" crossorigin;
                script { (PreEscaped(include_str!("theme.js"))) }
                @if kind == "category" || kind == "single" {
                    link rel="modulepreload" href="mantine_ui.js" crossorigin;
                    link rel="preload" href="mantine_ui_bg.wasm" as="fetch" type="application/wasm" crossorigin;
                    link rel="stylesheet" href="mantine.css";
                    link rel="stylesheet" href="examples.css";
                }
                link rel="stylesheet" href="site.css";
                script type="module" src="site.js" {}
            }
            body class=(format!("ui-{kind}")) {
                (header())
                main { (body) }
                @if kind != "single" { (footer()) }
                (dialogs())
                div role="status" id="ui-status" {}
            }
        }
    };
    write(path, page.into_string());
}

fn write_home(groups: &[Group], count: usize) {
    let description = format!(
        "Explore {count} interactive Mantine components for Leptos. Preview responsive designs and copy the Rust code and CSS into your project."
    );
    let body = html! {
        section class="ui-hero" aria-labelledby="hero-title" {
            div class="ui-container" {
                div class="ui-intro" {
                    div class="ui-eyebrow" { (icon(TbBrandRustOutline.data)) "Mantine UI for Rust" }
                    h1 id="hero-title" { span { (count) " components for Leptos" } br; "built with Mantine" }
                    p { "Build your next Leptos app with ready-to-use components. Try them in your browser, then copy the Rust code and CSS into your project." }
                    div class="ui-actions" {
                        a href="./#main" class="ui-action ui-main-action" { "Browse components" (icon(TbArrowDownOutline.data)) }
                        button type="button" data-start class="ui-action" { (icon(TbTerminal2Outline.data)) "Get started" }
                        a href=(REPO) class="ui-action ui-github" { (icon(TbBrandGithubOutline.data)) "GitHub" }
                    }
                }
                div class="ui-features" {
                    @for (pic, name, desc) in [
                        (TbCodeOutline.data, "Native Leptos", "Interactive examples written in Rust and compiled to WebAssembly."),
                        (TbPaletteOutline.data, "Light and dark", "Switch color schemes and customize each design with Mantine themes."),
                        (TbLicenseOutline.data, "Free and open source", "Use the components in personal and commercial projects under the MIT license.")
                    ] {
                        div {
                            span class="ui-feature-icon" { (icon(pic)) }
                            h2 { (name) }
                            p { (desc) }
                        }
                    }
                }
            }
        }
        div class="ui-container ui-groups" id="main" {
            @for group in groups {
                section {
                    div class="ui-section-heading" {
                        h2 { (group.title) }
                        span { (group.categories.iter().map(|c|c.examples.len()).sum::<usize>()) " components" }
                    }
                    div class="ui-grid" {
                        @for category in &group.categories {
                            @let asset = if category.id.ends_with("-cards") { "cards" } else { &category.id };
                            a class="ui-tile" href=(format!("category/{}/",category.id)) {
                                div class="ui-art" {
                                    @for theme in ["light","dark"] {
                                        img alt="" loading="lazy" class=(format!("ui-art-{theme}")) src=(format!("previews/{asset}-{theme}.svg"));
                                    }
                                }
                                div class="ui-label" {
                                    div {
                                        h3 { (category.title) }
                                        span { (category.examples.len()) (if category.examples.len()==1 { " component" } else { " components" }) }
                                    }
                                    (icon(TbArrowUpRightOutline.data))
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    write_page(
        "index.html",
        "Components for Leptos",
        &description,
        "home",
        body,
    );
}

fn canvas(category: &Category, example: &Example, single: bool) -> Markup {
    let slug = slug(&example.name);
    let title = &example.title;
    let git = format!("{REPO}/blob/main/ui/examples/{}/{slug}.rs", category.id);
    let link = format!("component/{slug}/");
    let anchor = format!("category/{}/#{slug}", category.id);
    let width = match example.width {
        Some(n) if n > 0 => format!("max-width:{n}px"),
        _ => String::new(),
    };
    html! {
        article class="ui-canvas" id=(slug) {
            div class="ui-toolbar" {
                div class="ui-caption" {
                    @if single {
                        a href=(anchor) class="ui-icon-btn" title="Back to category" aria-label="Back to category" { (icon(TbArrowLeftOutline.data)) }
                        h1 { (title) }
                    } @else {
                        h2 { a href=(anchor) { (title) } }
                        a href=(link) class="ui-icon-btn" title="Open standalone preview" aria-label=(format!("Open {title} in a new tab")) target="_blank" rel="noopener" { (icon(TbExternalLinkOutline.data)) }
                    }
                    a href=(git) class="ui-icon-btn" title="View Rust source on GitHub" aria-label="View Rust source on GitHub" target="_blank" rel="noopener" { (icon(TbBrandGithubOutline.data)) }
                    @if example.responsive { span class="ui-badge" { "Responsive" } }
                }
                div class="ui-tools" {
                    button type="button" class="ui-icon-btn ui-mobile" aria-label="Mobile preview" title="Mobile preview" aria-pressed="false" { (icon(TbDeviceMobileOutline.data)) }
                    div class="ui-tabs" role="group" aria-label=(format!("{title} view")) {
                        button type="button" data-view="preview" aria-pressed="true" { (icon(TbEyeOutline.data)) "Preview" }
                        button type="button" data-view="code" aria-pressed="false" { (icon(TbCodeOutline.data)) "Code" }
                    }
                }
            }
            div class="ui-stage" data-center[example.width.is_some()] data-dimmed[example.dimmed] {
                div class="ui-paper" {
                    div class="ui-example" style=(width) data-example=(slug) aria-busy="true" {}
                }
            }
            div class="ui-code" hidden {}
        }
    }
}

fn write_category(category: &Category, link: &str) {
    let body = html! {
        div class="ui-container ui-list" {
            a class="ui-back" href="./#main" { (icon(TbArrowLeftOutline.data)) "All categories" }
            div class="ui-section-heading" {
                h1 { (category.title) }
                @if category.examples.len()>1 {
                    select aria-label="Jump to component" class="ui-jump" {
                        option value="" { "Jump to component" }
                        @for e in &category.examples { option value=(slug(&e.name)) { (e.title) } }
                    }
                }
            }
            @for e in &category.examples { (canvas(category,e,false)) }
        }
    };
    write_page(
        &format!("{link}index.html"),
        &category.title,
        &format!(
            "Explore {} built with Mantine and Leptos. Preview and copy working Rust examples.",
            category.title.to_lowercase()
        ),
        "category",
        body,
    );
}

fn write(path: &str, contents: impl AsRef<[u8]>) {
    let file = Path::new(SITE).join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, contents).unwrap();
}

fn copy_dir(src: &Path, dest: &Path) {
    fs::create_dir_all(dest).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        let target = dest.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir(&path, &target);
        } else {
            fs::copy(path, target).unwrap();
        }
    }
}

fn main() {
    env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()).unwrap();
    let debug = env::args().any(|s| s == "--debug");
    let mut cargo = Command::new(env!("CARGO"));
    cargo.args([
        "build",
        "--locked",
        "--lib",
        "--target",
        "wasm32-unknown-unknown",
        "-p",
        "mantine-ui",
    ]);
    if !debug {
        cargo.arg("--release");
    }
    assert!(cargo.status().unwrap().success());
    let profile = if debug { "debug" } else { "release" };
    let dir = Path::new(SITE);
    if dir.exists() {
        fs::remove_dir_all(dir).unwrap();
    }
    copy_dir(Path::new("ui/public"), dir);
    Bindgen::new()
        .input_path(format!(
            "target/wasm32-unknown-unknown/{profile}/mantine_ui.wasm"
        ))
        .web(true)
        .unwrap()
        .typescript(false)
        .remove_name_section(!debug)
        .demangle(debug)
        .generate(dir)
        .unwrap();
    let groups: Vec<Group> = serde_json::from_str(include_str!("../catalog.json")).unwrap();
    let mut search = Vec::new();
    let mut count = 0;
    let mut demos = String::new();
    let mut sources = source::Sources::new();
    for c in groups.iter().flat_map(|g| &g.categories) {
        let link = format!("category/{}/", c.id);
        write_category(c, &link);
        search.push(json!([c.title, "Category", &link, &c.id]));
        for e in &c.examples {
            count += 1;
            let id = slug(&e.name);
            let url = format!("component/{id}/");
            search.push(json!([e.title, c.title, url, e.name]));
            write_page(
                &format!("{url}index.html"),
                &e.title,
                &format!(
                    "{} — a live Mantine example with Rust and CSS for Leptos.",
                    e.title
                ),
                "single",
                canvas(c, e, true),
            );
            demos.push_str(&sources.export(c, e, &id));
            demos.push('\n');
        }
    }
    write_home(&groups, count);
    write("search.json", serde_json::to_vec(&search).unwrap());
    write(
        "mantine.css",
        [
            mantine_styles::CORE,
            mantine_styles::CAROUSEL,
            mantine_styles::DROPZONE,
        ]
        .join("\n"),
    );
    write("examples.css", demos);
    write(".nojekyll", "");
    let licenses = html! {
        div class="ui-container ui-list" {
            a href="./" class="ui-back" { (icon(TbArrowLeftOutline.data)) "Home" }
            h1 { "Licenses" }
            @for (title, file) in [
                ("Mantine for Rust", "rust"), ("Mantine UI","mantine-ui"), ("Mantine", "mantine"),
                ("Tabler Icons", "tabler"), ("Outfit", "outfit")
            ] { p { a href=(format!("licenses/{file}.txt")) { (title) } } }
            p { a href="https://github.com/mantinedev/ui.mantine.dev" { "Original Mantine UI examples and illustrations" } }
            p { a href="https://unsplash.com" { "Photography by Unsplash contributors" } }
        }
    };
    write("licenses/mantine.txt", mantine_styles::LICENSE);
    write("licenses/rust.txt", include_str!("../../LICENSE"));
    write_page(
        "licenses/index.html",
        "Licenses",
        "Source and credits",
        "other",
        licenses,
    );
    let not_found = html! {
        div class="ui-container ui-list" {
            a class="ui-back" href="./#main" { (icon(TbArrowLeftOutline.data)) "All categories" }
            h1 { "404 · Page not found" }
            p { "Search for a component or browse all categories." }
        }
    };
    write_page(
        "404.html",
        "Page not found",
        "Page not found",
        "other",
        not_found,
    );
    println!("Built {count} examples in {SITE}");
}
