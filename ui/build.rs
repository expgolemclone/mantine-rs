use std::{env, fs, path::PathBuf};

fn main() {
    if env::var("CARGO_CFG_TARGET_ARCH").unwrap() != "wasm32" {
        return;
    }

    println!("cargo:rerun-if-changed=examples");
    println!("cargo:rerun-if-changed=catalog.json");
    let groups: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("catalog.json")).unwrap();
    let mut modules = String::new();
    let mut arms = String::new();
    let base = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("examples");
    for group in groups {
        for category in group["categories"].as_array().unwrap() {
            let dir = base.join(category["id"].as_str().unwrap());
            for example in category["examples"].as_array().unwrap() {
                let name = example["name"].as_str().unwrap();
                let slug = slug(name);
                let module = slug.replace('-', "_");
                let file = dir.join(format!("{slug}.rs"));
                modules.push_str(&format!("#[path = {file:?}] mod {module};\n"));
                arms.push_str(&format!("{slug:?} => {module}::{name}().into_any(),\n"));
            }
        }
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("examples.rs"), format!(
        "{modules}\nfn render(id: &str) -> AnyView {{ match id {{ {arms} _ => unreachable!() }} }}"
    )).unwrap();
}

include!("src/slug.rs");
