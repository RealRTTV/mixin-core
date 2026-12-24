use mixin_core::file::ParsedMixinFile;

#[test]
fn main() {
    let file = syn::parse_file(r#"
#![mixin("target_crate")]

#[inject(function = "main", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#).unwrap();

    let source_file = syn::parse_file(r#"
fn main() {
    println!("Hello, world!");
}
"#).unwrap();

    let mixin_file = match ParsedMixinFile::parse_from_file(file) {
        Ok(x) => x,
        Err(e) => panic!("{e}"),
    };

    let source_file = mixin_file.apply(source_file).unwrap();
    println!("{}", prettyplease::unparse(&source_file));
}