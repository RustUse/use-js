# use-react

React component and hook metadata primitives for `RustUse`.

## Experimental

`use-react` is experimental while `use-js` remains below `0.3.0`.

## Example

```rust
use use_react::{ReactComponentName, ReactHookName, ReactJsxRuntime};

let component = ReactComponentName::new("AppShell")?;
let hook = ReactHookName::new("useSession")?;

assert_eq!(component.as_str(), "AppShell");
assert_eq!(hook.as_str(), "useSession");
assert_eq!(ReactJsxRuntime::Automatic.as_str(), "automatic");
# Ok::<(), use_react::ReactNameError>(())
```

## Scope

- React component and hook name metadata.
- JSX runtime and file-kind labels.

## Non-goals

- React runtime behavior.
- JSX parsing or transforms.
- Component rendering or project scaffolding.

## License

Licensed under either Apache-2.0 or MIT.