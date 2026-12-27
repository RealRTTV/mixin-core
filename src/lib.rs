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
pub mod matches;

pub use path::*;

// todo: make the `__mixin` mod name have a dynamic integer suffix (ex: `__mixin_11`) to not conflict
// todo: make custom `matches` fn with infer on the types like a::b::<Foo as Bar<_>> for easier matching
// todo: impl the todo!() missing stuff
// todo: make AnyItem type to handle any item from anywhere
// todo: change the PathWithOrdinal ordinal to have a None variant with a fail on error for multiple matches
