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
pub mod err;
pub mod path_lookup;
pub mod serde;

pub use syn::*;

// stage 1
// todo: make the `__mixin` mod name have a dynamic integer suffix (ex: `__mixin_11`) to not conflict
// todo: add closures as items with #closure#1 as their tag
// todo: consider removing the generic args for a path segment being matched against, just only allow `PathArguments::None`. maybe, maybe not
// todo: consider how pub use exports are handled for this crate

// stage 2
// todo: add regular & shadow items

// stage 3
// todo: add all injectors
// todo: add all other annotations
// todo: add docs
