pub mod at {
    pub mod attr;
    pub mod head;
}
pub mod file;
pub mod injectors {
    pub mod inject;
    pub mod item;
}
pub mod syn {
    mod any_item;
    mod matches;
    mod path;

    pub use any_item::*;
    pub use matches::*;
    pub use path::*;
}
pub mod path_lookup;
pub mod serde;
pub mod err;

pub use syn::*;

// todo: make the `__mixin` mod name have a dynamic integer suffix (ex: `__mixin_11`) to not conflict
// todo: impl the todo!() missing stuff
// todo: add targets for constant items
// todo: make AnyItem type to handle any item from anywhere
// todo: consider how pub use exports are handled for this crate
// todo: change ordinal to suffix per path segment, ex: `main::inner#0`
