use use_pnpm::{PnpmCommand, PnpmFilter, PnpmLockfile};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filter = PnpmFilter::new("./packages/app")?;

    assert_eq!(filter.as_str(), "./packages/app");
    assert_eq!("install".parse::<PnpmCommand>()?, PnpmCommand::Install);
    assert_eq!(PnpmLockfile::Workspace.as_str(), "pnpm-lock.yaml");
    Ok(())
}
