use mixin_core::file::ParsedMixinFile;

#[test]
fn main() {
    // todo: make it support not just `target = ".."` and support inline variations via serde coolness
    let file = syn::parse_file(r#"
#![mixin(target = "target_crate")]

#[inject(function = "main", at = { value = "HEAD" })]
fn at_head() {
    println!("Injected!!!");
}
"#).unwrap();

    let mixin_file = match ParsedMixinFile::parse_from_file(file) {
        Ok(x) => x,
        Err(e) => panic!("{e}"),
    };
}