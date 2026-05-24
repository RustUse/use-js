use use_lit::{LitElementName, LitPropertyName, LitTemplateKind};

fn main() -> Result<(), use_lit::LitNameError> {
    let element = LitElementName::new("app-shell")?;
    let property = LitPropertyName::new("isOpen")?;

    assert_eq!(element.as_str(), "app-shell");
    assert_eq!(property.as_str(), "isOpen");
    assert_eq!(LitTemplateKind::Html.as_str(), "html");
    Ok(())
}
