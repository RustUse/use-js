use use_js_identifier::{JsIdentifier, is_valid_ascii_js_identifier};

fn main() -> Result<(), use_js_identifier::JsIdentifierError> {
    let identifier = JsIdentifier::new("createApp")?;

    assert_eq!(identifier.as_str(), "createApp");
    assert!(is_valid_ascii_js_identifier("$value_1"));
    Ok(())
}
