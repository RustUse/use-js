use use_js_value::JsPrimitiveValue;

fn main() {
    let value = JsPrimitiveValue::String(String::from("hello"));

    assert_eq!(value.type_name(), "string");
    assert!(value.is_truthy_like());
    assert!(!value.is_nullish());
}
