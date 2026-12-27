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
fn inject_at_obscure_inner_function_head() {
    try_apply_mixin(r#"
#![mixin(dep)]

#[inject(function = "main::inner", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#, r#"
fn main() {
    let _ = 1 + {
        fn inner() -> &'static str {
            "Hello, world!"
        }

        println!("{}", inner());
        2
    };
}
"#,
"Injected!!!\nHello, world!\n");
}

#[test]
fn inject_at_ordinal_0_inner_function_head() {
    try_apply_mixin(r#"
#![mixin(dep)]

#[inject(function = { path = "main::inner", ordinal = 0 }, at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#, r#"
fn main() {
    {
        fn inner() -> &'static str {
            "Hello, world!"
        }
    }
    {
        fn inner() -> &'static str {
            "Hello, world!"
        }

        println!("{}", inner());
    }
}
"#,
"Hello, world!\n");
}

#[test]
fn inject_at_ordinal_1_inner_function_head() {
    try_apply_mixin(r#"
#![mixin(dep)]

#[inject(function = { path = "main::inner", ordinal = 1 }, at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#, r#"
fn main() {
    {
        fn inner() -> &'static str {
            "Hello, world!"
        }
    }
    {
        fn inner() -> &'static str {
            "Hello, world!"
        }

        println!("{}", inner());
    }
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

#[test]
#[should_panic]
fn inject_without_ordinal() {
    try_apply_mixin(r#"
#![mixin(dep)]

#[inject(function = "main::inner", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#, r#"
fn main() {
    {
        fn inner() -> &'static str {
            "Hello, world!"
        }
    }
    {
        fn inner() -> &'static str {
            "Hello, world!"
        }
    }
}
"#,
"Hello, world!\n");
}
