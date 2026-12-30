use mixin_core::syn::MatchesExt;

fn matches(a: &str, b: &str) {
    let a = syn::parse_str::<syn::Type>(a).unwrap();
    let b = syn::parse_str::<syn::Type>(b).unwrap();
    assert!(a.matches(&b), "{a:?} does not match {b:?}");
}

fn matches_path(a: &str, b: &str) {
    let a = syn::parse_str::<mixin_core::syn::Path>(a).unwrap();
    let b = syn::parse_str::<mixin_core::syn::Path>(b).unwrap();
    assert!(a.matches(&b), "{a:?} does not match {b:?}");
}

fn does_not_match(a: &str, b: &str) {
    let a = syn::parse_str::<syn::Type>(a).unwrap();
    let b = syn::parse_str::<syn::Type>(b).unwrap();
    assert!(!a.matches(&b), "{a:?} matches {b:?}");
}

#[test]
fn test_matches() {
    matches("_", "ConcreteType");
    matches("_", "path::to::ConcreteType");
    matches("ConcreteType<i32>", "path::to::ConcreteType<i32>");
    matches("ConcreteType<_>", "path::to::ConcreteType<i32>");
    does_not_match("bananas::ConcreteType<_>", "path::to::ConcreteType<i32>");
    matches_path("a::b::<Foo as Bar<_>>", "a::b::<Foo as Bar<i32>>");
    matches_path("a::_::<Foo as Bar<_>>", "a::b::<Foo as Bar<i32>>");
}
