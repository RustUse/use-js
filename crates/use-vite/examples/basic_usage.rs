use use_vite::{ViteConfigFile, ViteFrameworkPreset, ViteMode};

fn main() -> Result<(), use_vite::ViteTextError> {
    let mode = ViteMode::new("development")?;

    assert_eq!(mode.as_str(), "development");
    assert_eq!(ViteConfigFile::TypeScript.as_str(), "vite.config.ts");
    assert_eq!(ViteFrameworkPreset::React.as_str(), "react");
    Ok(())
}
