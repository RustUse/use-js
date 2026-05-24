use use_angular::{AngularArtifactKind, AngularModuleName, AngularSelector};

fn main() -> Result<(), use_angular::AngularNameError> {
    let selector = AngularSelector::new("app-root")?;
    let module = AngularModuleName::new("AppModule")?;

    assert_eq!(selector.as_str(), "app-root");
    assert_eq!(module.as_str(), "AppModule");
    assert_eq!(AngularArtifactKind::Component.as_str(), "component");
    Ok(())
}
