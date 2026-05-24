use use_bun::{BunCommand, BunLockfile, BunVersion};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let version: BunVersion = "1.1.8".parse()?;

    assert_eq!(version.major(), 1);
    assert_eq!("install".parse::<BunCommand>()?, BunCommand::Install);
    assert_eq!(BunLockfile::Binary.as_str(), "bun.lockb");
    Ok(())
}
