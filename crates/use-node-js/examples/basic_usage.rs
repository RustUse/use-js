use use_node_js::{NodePackageManagerPreference, NodeVersion};

fn main() -> Result<(), use_node_js::NodeVersionParseError> {
    let version: NodeVersion = "v20.11.1".parse()?;

    assert_eq!(version.major(), 20);
    assert_eq!(NodePackageManagerPreference::Pnpm.as_str(), "pnpm");
    Ok(())
}
