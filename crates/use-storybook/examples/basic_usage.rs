use use_storybook::{StorybookArgName, StorybookControlKind, StorybookStoryName};

fn main() -> Result<(), use_storybook::StorybookNameError> {
    let story = StorybookStoryName::new("Primary")?;
    let arg = StorybookArgName::new("button.label")?;

    assert_eq!(story.as_str(), "Primary");
    assert_eq!(arg.as_str(), "button.label");
    assert_eq!(StorybookControlKind::Select.as_str(), "select");
    Ok(())
}
