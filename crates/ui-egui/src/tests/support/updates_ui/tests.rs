/// The release the tests offer.
#[cfg(not(target_arch = "wasm32"))]
fn release_99() -> craft::update::Release {
    craft::update::Release {
        tag: "v99.0.0".into(),
        version: craft::update::parse_version("99.0.0"),
        name: "Atelier Quill 99.0.0".into(),
        html_url: "https://github.com/Aetherion-Nation-Builders/atelier-quill/releases/tag/v99.0.0".into(),
        ..Default::default()
    }
}
