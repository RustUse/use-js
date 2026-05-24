use use_js_module::{JsModuleKind, JsModuleSpecifier};

fn main() -> Result<(), use_js_module::JsModuleSpecifierError> {
    let specifier = JsModuleSpecifier::new("./app.js")?;

    assert_eq!(specifier.as_str(), "./app.js");
    assert_eq!(JsModuleKind::Esm.to_string(), "esm");
    Ok(())
}
