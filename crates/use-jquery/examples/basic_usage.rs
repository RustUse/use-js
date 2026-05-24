use use_jquery::{JqueryAjaxMethod, JqueryEventName, JquerySelector};

fn main() -> Result<(), use_jquery::JqueryTextError> {
    let selector = JquerySelector::new(".todo-item")?;
    let event = JqueryEventName::new("click.app")?;

    assert_eq!(selector.as_str(), ".todo-item");
    assert_eq!(event.as_str(), "click.app");
    assert_eq!(JqueryAjaxMethod::Post.as_str(), "POST");
    Ok(())
}
