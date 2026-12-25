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
