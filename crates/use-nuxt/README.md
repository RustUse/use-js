# use-nuxt

Nuxt app structure metadata primitives for `RustUse`.

## Experimental

`use-nuxt` is experimental while `use-js` remains below `0.3.0`.

## Example

```rust
use use_nuxt::{NuxtConfigFile, NuxtDirectoryKind, NuxtRenderingMode, NuxtVersionFamily};

assert_eq!(NuxtVersionFamily::Nuxt3.as_str(), "nuxt3");
assert_eq!(NuxtDirectoryKind::Composables.as_str(), "composables");
assert_eq!(NuxtRenderingMode::Ssr.as_str(), "ssr");
assert_eq!(NuxtConfigFile::TypeScript.as_str(), "nuxt.config.ts");
```

## Scope

- Nuxt version-family labels.
- Directory, rendering-mode, and config-file labels.

## Non-goals

- Running Nuxt.
- Generating app structure.
- Parsing config or route files.

## License

Licensed under either Apache-2.0 or MIT.