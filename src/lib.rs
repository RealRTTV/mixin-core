pub(crate) mod at {
    pub mod attr;
    pub mod head;
}
pub mod file;
pub(crate) mod injectors {
    pub mod inject;
    pub mod item;
}
pub(crate) mod ctx;
pub mod err;
pub mod path_lookup;
pub(crate) mod serde;
pub mod syn;

// stage 1
// todo: copy moves over
// todo: make foreign mod work perfectly by making it use #extern
// todo: add struct, union & enum fields in paths
// todo: consider how pub use exports are handled for this crate

// stage 2
// todo: add regular & shadow items

// stage 3
// todo: add all injectors
// todo: add all other annotations
// todo: add docs
