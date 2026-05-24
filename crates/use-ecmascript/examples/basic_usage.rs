use use_ecmascript::{ES2024, EcmaScriptTarget};

fn main() -> Result<(), use_ecmascript::EcmaScriptParseError> {
    let target: EcmaScriptTarget = "es2024".parse()?;

    assert_eq!(target, ES2024);
    assert_eq!(target.to_string(), "ES2024");
    Ok(())
}
