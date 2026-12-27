// Sunbird loads a component, while rustc emits a core WebAssembly module.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let module = std::fs::read("target/wasm32-unknown-unknown/release/omarchy_themes.wasm")?;
    let component = wit_component::ComponentEncoder::default()
        .module(&module)?
        .validate(true)
        .encode()?;
    std::fs::write("target/omarchy-themes.wasm", component)?;
    Ok(())
}
