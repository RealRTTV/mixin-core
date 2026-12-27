pub mod at {
    pub mod attr;
    pub mod head;
    pub mod target_item;
}
pub mod file;
pub mod injectors {
    pub mod inject;
    pub mod item;
}
pub mod apply_ctx;
pub mod matches;
pub mod path;
pub mod path_lookup;
pub mod serde;

pub use path::*;

// todo: make the `__mixin` mod name have a dynamic integer suffix (ex: `__mixin_11`) to not conflict
// todo: impl the todo!() missing stuff
// todo: make AnyItem type to handle any item from anywhere
