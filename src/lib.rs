pub mod at;
pub mod file;
pub mod injectors {
    pub mod inject;
    pub mod item;
}
pub mod apply_ctx;
pub mod path;
pub mod path_lookup;
pub mod serde;

pub use path::*;

// todo: make the `__mixin` mod name have a dynamic integer suffix (ex: `__mixin_11`) to not conflict
// todo: use a fake `dep::<Foo as Bar>::baz` path format to indicate impl for traits. (with _ infer on the types for easier matching)
// todo: impl the todo!() missing stuff
