mod path_lookup;

use path_lookup::try_apply_mixin;

#[test]
fn inject_at_function_head() {
    try_apply_mixin(r#"
#![mixin(dep)]

#[inject(function = "main", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#, r#"
fn main() {
    println!("Hello, world!");
}
"#,
"Injected!!!\nHello, world!\n");
}

#[test]
fn inject_at_inner_function_head() {
    try_apply_mixin(r#"
#![mixin(dep)]

#[inject(function = "main::inner", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#, r#"
fn main() {
    fn inner() {
        println!("Hello, world!");
    }

    inner()
}
"#,
"Injected!!!\nHello, world!\n");
}

#[test]
fn inject_at_static_method_head() {
    try_apply_mixin(r#"
#![mixin(dep)]

#[inject(function = "Foo::bar", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#, r#"
struct Foo;

impl Foo {
    fn bar() {
        println!("Hello, world!");
    }
}

fn main() {
    Foo::bar();
}
"#,
"Injected!!!\nHello, world!\n");
}
