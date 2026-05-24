# use-vite

Vite config and framework preset primitives for `RustUse`.

## Experimental

`use-vite` is experimental while `use-js` remains below `0.3.0`.

## Example

```rust
use use_vite::{ViteConfigFile, ViteFrameworkPreset, ViteMode};

let mode = ViteMode::new("development")?;

assert_eq!(mode.as_str(), "development");
assert_eq!(ViteConfigFile::TypeScript.as_str(), "vite.config.ts");
assert_eq!(ViteFrameworkPreset::React.as_str(), "react");
# Ok::<(), use_vite::ViteTextError>(())
```

## Scope

- Vite config file labels.
- Mode and plugin-name metadata.
- Common framework preset labels.

## Non-goals

- Running Vite.
- Transforming modules.
- Reading or writing config files.

## License

Licensed under either Apache-2.0 or MIT.