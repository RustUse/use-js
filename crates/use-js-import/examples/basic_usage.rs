use use_js_import::{JsImportKind, JsImportSpecifier, JsImportStatementParts};
use use_js_module::JsModuleSpecifier;

fn main() -> Result<(), use_js_module::JsModuleSpecifierError> {
    let source = JsModuleSpecifier::new("react")?;
    let parts = JsImportStatementParts::new(JsImportKind::Named, source)
        .with_specifier(JsImportSpecifier::named("useState", Some("useState")));

    assert_eq!(parts.kind(), JsImportKind::Named);
    assert_eq!(parts.source().as_str(), "react");
    Ok(())
}
