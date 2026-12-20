use wasm_bindgen_cli_support::Bindgen;

fn main() {
    Bindgen::new()
        .input_path("target/wasm32-unknown-unknown/debug/fixture.wasm")
        .web(true)
        .unwrap()
        .typescript(false)
        .generate("target/fixture")
        .unwrap();
}
