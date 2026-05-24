use use_qwik::{QwikCityRouteKind, QwikComponentName, QwikOptimizerMode};

fn main() -> Result<(), use_qwik::QwikNameError> {
    let component = QwikComponentName::new("HeroPanel")?;

    assert_eq!(component.as_str(), "HeroPanel");
    assert_eq!(QwikOptimizerMode::Production.as_str(), "production");
    assert_eq!(QwikCityRouteKind::Endpoint.as_str(), "endpoint");
    Ok(())
}
