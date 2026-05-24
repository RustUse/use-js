# RustUse/use-js

Composable JavaScript ecosystem primitives for `RustUse`.

`use-js` is a focused RustUse set for representing JavaScript, TypeScript, runtime, package metadata, package manager, build-tool, and frontend framework/library concepts as small Rust primitives. It is not a JavaScript runtime, parser, transpiler, bundler, framework, package manager, or project scaffold generator.

## Workspace crates

| Crate               | Path                        | Purpose                                                                            |
| ------------------- | --------------------------- | ---------------------------------------------------------------------------------- |
| `use-js`            | `crates/use-js/`            | Facade over the focused JavaScript ecosystem crates                                |
| `use-ecmascript`    | `crates/use-ecmascript/`    | ECMAScript edition and target primitives                                           |
| `use-js-identifier` | `crates/use-js-identifier/` | ASCII-safe JavaScript identifier validation                                        |
| `use-js-keyword`    | `crates/use-js-keyword/`    | JavaScript keyword and reserved-word vocabulary                                    |
| `use-js-value`      | `crates/use-js-value/`      | JavaScript-like primitive value metadata                                           |
| `use-js-module`     | `crates/use-js-module/`     | Module kind, format, and specifier primitives                                      |
| `use-js-import`     | `crates/use-js-import/`     | Import statement metadata primitives                                               |
| `use-js-export`     | `crates/use-js-export/`     | Export statement metadata primitives                                               |
| `use-ts`            | `crates/use-ts/`            | TypeScript version, target, and option-adjacent enums                              |
| `use-tsconfig`      | `crates/use-tsconfig/`      | Partial practical `tsconfig.json` metadata primitives                              |
| `use-node-js`       | `crates/use-node-js/`       | Node.js runtime metadata primitives                                                |
| `use-deno`          | `crates/use-deno/`          | Deno runtime metadata and permission labels                                        |
| `use-bun`           | `crates/use-bun/`           | Bun version, command, and lockfile primitives                                      |
| `use-package-json`  | `crates/use-package-json/`  | `package.json` metadata primitives                                                 |
| `use-npm`           | `crates/use-npm/`           | npm command, registry, and package spec primitives                                 |
| `use-pnpm`          | `crates/use-pnpm/`          | pnpm command, workspace, lockfile, and filter primitives                           |
| `use-yarn`          | `crates/use-yarn/`          | Yarn command, version-family, workspace, and lockfile primitives                   |
| `use-vite`          | `crates/use-vite/`          | Vite config, mode, plugin, and framework preset primitives                         |
| `use-react`         | `crates/use-react/`         | React component, hook, JSX runtime, and file-kind primitives                       |
| `use-vue`           | `crates/use-vue/`           | Vue component, file-kind, API style, and directive primitives                      |
| `use-nuxt`          | `crates/use-nuxt/`          | Nuxt version, directory, rendering, and config-file primitives                     |
| `use-astro`         | `crates/use-astro/`         | Astro integration, content collection, rendering, and config primitives            |
| `use-angular`       | `crates/use-angular/`       | Angular selector, artifact, module, standalone, and config primitives              |
| `use-preact`        | `crates/use-preact/`        | Preact component, hook, JSX runtime, file-kind, and compat-mode primitives         |
| `use-svelte`        | `crates/use-svelte/`        | Svelte component, directive, file-kind, and `SvelteKit` primitives                 |
| `use-solid`         | `crates/use-solid/`         | `SolidJS` component, signal, primitive-kind, file-kind, and JSX runtime primitives |
| `use-jquery`        | `crates/use-jquery/`        | jQuery selector, plugin, event, effect, version, and AJAX method primitives        |
| `use-qwik`          | `crates/use-qwik/`          | Qwik component, route, optimizer, directory, and config primitives                 |
| `use-lit`           | `crates/use-lit/`           | Lit element, property, decorator, file-kind, and template primitives               |
| `use-next`          | `crates/use-next/`          | `Next.js` route, rendering, runtime, metadata, and config primitives               |
| `use-remix`         | `crates/use-remix/`         | Remix route, file, directory, rendering, config, and data-function primitives      |
| `use-storybook`     | `crates/use-storybook/`     | Storybook story, component title, control, addon, framework, and config primitives |

## Experimental

`use-js` is experimental while the workspace remains below `0.3.0`. Expect small API adjustments during the first release wave.

## Example

```rust
use use_js::{EcmaScriptTarget, JsIdentifier, PackageName, ReactComponentName};

let target: EcmaScriptTarget = "es2024".parse()?;
let identifier = JsIdentifier::new("createApp")?;
let package = PackageName::new("@rustuse/example")?;
let component = ReactComponentName::new("AppShell")?;

assert_eq!(target.to_string(), "ES2024");
assert_eq!(identifier.as_str(), "createApp");
assert!(package.is_scoped());
assert_eq!(component.as_str(), "AppShell");
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Scope

- Small, dependency-light Rust primitives for JavaScript ecosystem concepts.
- Lightweight validation for names, labels, versions, options, and metadata shapes.
- Facade access through `use-js` plus narrow focused crates for direct use.

## Non-goals

- Running JavaScript or TypeScript.
- Parsing complete JavaScript, TypeScript, JSX, framework component, route, story, template, or config source files.
- Shelling out to `node`, `npm`, `pnpm`, `yarn`, `bun`, `deno`, `vite`, `nuxt`, `next`, `remix`, or `storybook`.
- Implementing a bundler, package manager, framework, transpiler, or project generator.
- Depending on SWC, Oxc, Babel, TypeScript, or other parser/toolchain crates in this first pass.

## Feature model

The `use-js` facade defaults to `full`, which re-exports every focused crate. Consumers can disable defaults and enable only the child crate features they need.

The `serde` feature forwards optional derives for metadata crates where plain data models benefit from serialization support.

## Node package name

The Node runtime crate lives at `crates/use-node-js/`, publishes as `use-node-js`, and exposes the Rust library name `use_node_js`. RustUse already has a graph crate named `use-node`, so this set keeps the Node.js crate identity explicit while avoiding a package-name collision.

## Development

```sh
cargo fmt --all --check
cargo check --workspace --all-features
cargo check --workspace --all-features --examples
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
```

## License

Licensed under either of the following, at your option:

- Apache License, Version 2.0
- MIT license
