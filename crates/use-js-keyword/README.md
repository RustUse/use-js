# use-js-keyword

JavaScript keyword and reserved-word primitives for `RustUse`.

## Experimental

`use-js-keyword` is experimental while `use-js` remains below `0.3.0`.

## Example

```rust
use use_js_keyword::{JsKeyword, is_js_keyword, is_js_reserved_word};

let keyword: JsKeyword = "await".parse()?;

assert_eq!(keyword.as_str(), "await");
assert!(is_js_keyword("class"));
assert!(is_js_reserved_word("interface"));
# Ok::<(), use_js_keyword::JsKeywordParseError>(())
```

## Scope

- Common JavaScript keywords.
- Common future and strict-mode reserved words.
- Lightweight vocabulary checks for metadata and validation helpers.

## Non-goals

- Context-sensitive parser behavior.
- Version-specific reserved-word tables.
- Full ECMAScript lexical analysis.

## License

Licensed under either Apache-2.0 or MIT.