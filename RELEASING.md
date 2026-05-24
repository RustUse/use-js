# Releasing

`use-js` uses lockstep `0.x.y` versioning for the facade and focused crates.

Before the first public release, publish every focused crate first, wait for crates.io index propagation, then publish the `use-js` facade.

## Local checks

```sh
cargo fmt --all --check
cargo check --workspace --all-features
cargo check --workspace --all-features --examples
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
```

## Publish order

Follow the `first-publish-candidates` list in `Cargo.toml`. The `use-node-js` package is intentionally named that way because `use-node` is already used by the RustUse graph set.