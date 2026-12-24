use mixin_core::serde::DeserializableTokenStream;
use proc_macro2::TokenStream;
use serde::{Deserialize, Deserializer};

fn from_str<'de, T: Deserialize<'de>>(s: &str) -> Result<T, <&mut DeserializableTokenStream as Deserializer<'_>>::Error> {
    let mut de: DeserializableTokenStream = s.parse::<TokenStream>().expect("Valid token stream").into();
    T::deserialize(&mut de)
}

#[test] fn to_json_test1() { assert_eq!(from_str::<serde_json::Value>(r#"{ foo = 1, bar = 2, baz = 3 }"#).unwrap(), serde_json::json!({ "foo": 1, "bar": 2, "baz": 3 })); }
#[test] fn to_json_test2() { assert_eq!(from_str::<serde_json::Value>(r#"3"#).unwrap(), serde_json::json!(3)); }
#[test] fn to_json_test3() { assert_eq!(from_str::<serde_json::Value>(r#"3.14_f32"#).unwrap(), serde_json::json!(3.14_f32)); }
#[test] fn to_json_test4() { assert_eq!(from_str::<serde_json::Value>(r#"[1, 2, 3]"#).unwrap(), serde_json::json!([1, 2, 3])); }
#[test] fn to_json_test5() { assert_eq!(from_str::<serde_json::Value>(r#"{ a = 1 }"#).unwrap(), serde_json::json!({ "a": 1 })); }
#[test] fn to_json_test6() { assert_eq!(from_str::<serde_json::Value>(r#"{}"#).unwrap(), serde_json::json!({})); }
#[test] fn to_json_test7() { assert_eq!(from_str::<serde_json::Value>(r#"{ foo = "hi", bar = 2, baz = 3 }"#).unwrap(), serde_json::json!({ "foo": "hi", "bar": 2, "baz": 3 })); }

#[test]
fn test_struct() {
    #[derive(Deserialize, PartialEq, Debug)]
    struct Test {
        int: u32,
        seq: Vec<String>,
    }

    let j = r#"{ int = 1, seq = ["a", "b"] }"#;
    let expected = Test {
        int: 1,
        seq: vec!["a".to_owned(), "b".to_owned()],
    };
    assert_eq!(expected, from_str(j).unwrap());
}

#[test]
fn test_enum() {
    #[derive(Deserialize, PartialEq, Debug)]
    enum E {
        Unit,
        Newtype(u32),
        Tuple(u32, u32),
        Struct { a: u32 },
    }

    let j = r#""Unit""#;
    let expected = E::Unit;
    assert_eq!(expected, from_str(j).unwrap());

    let j = r#"{ Newtype = 1 }"#;
    let expected = E::Newtype(1);
    assert_eq!(expected, from_str(j).unwrap());

    let j = r#"{ Tuple = [1, 2] }"#;
    let expected = E::Tuple(1, 2);
    assert_eq!(expected, from_str(j).unwrap());

    let j = r#"{ Struct = { a = 1 } }"#;
    let expected = E::Struct { a: 1 };
    assert_eq!(expected, from_str(j).unwrap());
}
