use crate::path_lookup::try_apply_mixin;

mod path_lookup;

#[test]
fn simple_before_stmt() {
    try_apply_mixin(r#"
#![mixin(dep)]

#[inject(item = "main", at = { value = "STATEMENT", target = "println!(...);" })]
fn before_world() {
    print!("mom\nHello, ");
}
"#, r#"
fn main() {
    print!("Hello, ");
    println!("world!");
}
"#, "Hello, mom\nHello, world!\n");
}
