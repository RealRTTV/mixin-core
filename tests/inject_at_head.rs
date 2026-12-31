mod path_lookup;

use path_lookup::try_apply_mixin;

#[test]
fn inject_at_function_head() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "main", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
fn main() {
    println!("Hello, world!");
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_at_inner_function_head() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "main::inner", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
fn main() {
    fn inner() {
        println!("Hello, world!");
    }

    inner()
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_at_obscure_inner_function_head() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "main::inner", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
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
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_at_ordinal_1_inner_function_head() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "main::inner#1", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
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
        "Hello, world!\n",
    );
}

#[test]
fn inject_at_ordinal_2_inner_function_head() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "main::inner#2", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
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
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_at_static_method_head() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "Foo::bar", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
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
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_at_static_method_with_type_bounds_head() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "Foo<_>::bar", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
struct Foo<T>(core::marker::PhantomData<T>);

impl<T: Clone> Foo<T> {
    fn bar(&self) {
        println!("Hello, world!");
    }
}

impl<T: Clone> Foo<T> {
    fn baz(&self) {
        println!("Hello, world!");
    }
}

fn main() {
    Foo(core::marker::PhantomData::<i32>).bar();
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_trait_bound_at_head() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "<Foo<_> as Debug>::fmt", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
struct Foo<T>(T);

impl<T> core::fmt::Debug for Foo<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use core::fmt::Write;
        
        write!(f, "Hello, world!")?;
        Ok(())
    }
}

fn main() {
    println!("{:?}", Foo(()));
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
#[should_panic(expected = "aaa")]
fn inject_without_ordinal() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "main::inner", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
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
        "Hello, world!\n",
    );
}

#[test]
fn inject_at_two_inner_functions_head() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = ["main::inner#1", "main::inner#2"], at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
fn main() {
    {
        fn inner() -> &'static str {
            "Hello, world!"
        }

        println!("{}", inner());
    }
    {
        fn inner() -> &'static str {
            "Hello, world!"
        }

        println!("{}", inner());
    }
}
"#,
        "Injected!!!\nHello, world!\nInjected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_at_head_trait_default() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "Trait::foo", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
trait Trait {
    fn foo() { println!("Hello, world!"); }
}

struct Baz;

impl Trait for Baz {}

fn main() {
    Baz::foo();
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
#[should_panic(expected = "aaa")]
fn inject_at_head_dodge_generic_arg_1() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "Foo<_>::bar#1", at = "HEAD")]
const fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
struct Foo<const N: usize>;

impl Foo<{ const fn bar() -> usize { 4 } bar() }> {
    fn bar() {
        println!("Hello, world!");
    }
}

fn main() {
    Foo::<4>::bar();
}
"#,
        "Hello, world!\n",
    );
}

#[test]
fn inject_at_head_dodge_generic_arg_2() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "Foo<_>::bar#2", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
struct Foo<const N: usize>;

impl Foo<{ const fn bar() -> usize { 4 } bar() }> {
    fn bar() {
        println!("Hello, world!");
    }
}

fn main() {
    Foo::<4>::bar();
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_at_head_dodge_existing_mixin_fn() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "main", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
fn main() {
    mod __mixincore_injectormixin_num_0 {}
    
    println!("Hello, world!");
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_at_head_dodge_existing_mixin_local() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "main", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
fn main() {
    let __mixincore_injectormixin_num_0 = ();
    
    println!("Hello, world!");
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_at_head_of_closure() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "main::#closure#1", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
fn main() {
    let closure = || println!("Hello, world!");
    closure();
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn inject_at_head_of_async() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "main::#async#1", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
        r#"
use std::{
    future::{Future, IntoFuture},
    task::{Context, Poll, Waker}
};

fn block_on<F: IntoFuture>(fut: F) -> F::Output {
    let mut fut = core::pin::pin!(fut.into_future());

    let mut context = Context::from_waker(&Waker::noop());

    loop {
        match fut.as_mut().poll(&mut context) {
            Poll::Pending => {},
            Poll::Ready(item) => break item,
        }
    }
}

fn main() {
    let future = async { println!("Hello, world!") };
    block_on(future);
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}

#[test]
fn simple_cancellable() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "get_random_number", at = "HEAD", cancellable = true)]
fn override_with_four() -> Option<i32> {
    Some(4)
}
"#,
        r#"

#[must_use]
fn get_random_number() -> i32 {
    5
}

fn main() {
    println!("{}", get_random_number());
}
"#,
        "4\n",
    );
}

#[test]
fn change_constant_to_work() {
    try_apply_mixin(
        r#"
#![mixin(dep)]

#[inject(function = "Foo<_>::bar#2", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}

#[inject(function = "Foo<_>::bar#1", at = "HEAD", cancellable = true)]
const fn change_to_three() -> Option<usize> {
    Some(3)
}
"#,
        r#"
struct Foo<const N: usize>;

impl Foo<{ const fn bar() -> usize { 4 } bar() }> {
    fn bar() {
        println!("Hello, world!");
    }
}

fn main() {
    Foo::<3>::bar();
}
"#,
        "Injected!!!\nHello, world!\n",
    );
}
