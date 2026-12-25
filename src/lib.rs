pub mod at;
pub mod file;
pub mod injectors {
    pub mod inject;
    pub mod item;
}
pub mod apply_ctx;
pub mod path_ext;
pub mod path_lookup;
pub mod serde;

// todo: make the `__mixin` mod name have a dynamic integer suffix (ex: `__mixin_11`) to not conflict

// todo: refactor the name system.
// `#![mixin(path::to::file)]` holds a path (need not correlate to a singular source file).
// `#[injector(function = "")]` holds the second half of this path.
// when concatinated, navigation via trait gets a source file path and &mut ref to the item, plus an ability to add items at that level. (use a pub trait impl for navigation by path so stuff can use this as a lib)
// optionally `#![mixin(::)]` for wildcard no base for concat
