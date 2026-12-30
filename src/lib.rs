pub(crate) mod at {
    pub(crate) mod attr;
    pub(crate) mod head;
}
pub mod file;
pub(crate) mod injectors {
    pub(crate) mod inject;
    pub(crate) mod item;
}
pub(crate) mod ctx;
pub mod err;
pub mod path_lookup;
pub(crate) mod serde;
pub mod syn;

// stage 1
// todo: add closures as items with #closure#1 as their tag -- which means also don't search through the body/args of a closure since that's considered another item.
// todo: consider how pub use exports are handled for this crate

// stage 2
// todo: add regular & shadow items

// stage 3
// todo: add all injectors
// todo: add all other annotations
// todo: add docs
