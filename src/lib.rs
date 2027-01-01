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

// unsolved
// todo: how do i make a function async that isn't async
// todo: how do i wrap something in an Rc or RefCell

// stage 1
// todo: how call before expr without semantic changes; SOLVED: ({ before(); }, $expr).1 and ($expr, { after(); }).0
// todo: copy moves over
// todo: make foreign mod work perfectly by making it use #extern
// todo: add struct, union & enum fields in paths
// todo: consider how pub use exports are handled for this crate
// todo: add fn item to trait (must have a default, have to remain dyn-compatible only if already dyn compatible)
// todo: inject at HEAD either finds the body block expr to be empty, in which case it inserts a unit expr, or return an expr, then it's an inject_before_expr
// todo: inject before / after EXPRESSION
// todo: inject before / after STATEMENT
// todo: #[unique] renaming

// stage 2
// todo: await = true for injectors
// todo: try = true for injectors
// todo: #[shadow] items (just add them in the use statements)
// todo: #[accessible] (easy)
// todo: #[mutable] (easy)
// todo: all the other injectors, injecting before seems really hard, after is easy cause it's just a match
// todo: add docs
