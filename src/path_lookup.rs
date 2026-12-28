use core::fmt::Display;
use std::error::Error;

use crate::AnyItem;
use crate::AnyItemMut;

pub struct AdditionalItemInfo {
    pub path_ordinal: usize,
}

pub trait PathLookup {
    type Error: Error;

    fn custom_err(msg: impl Display) -> Self::Error;

    /// Opens a path in the lookup's storage, returning the item associated with that path.
    ///
    /// # Examples
    /// ```rust
    /// // my_dependency/src/lib.rs
    /// fn main() { ... }
    /// ```
    ///
    /// ```rust
    /// let main_function = path_lookup.item_at_path(syn::parse_quote!(my_dependency::main))?;
    /// ```
    ///
    /// Will fail if the path
    fn item_at_path(
        &mut self,
        path: crate::Path,
        ordinal: usize,
    ) -> Result<(AnyItemMut<'_>, AdditionalItemInfo), Self::Error>;

    /// Opens a path in the lookup's storage, returning an iterator of the siblings to an item (including the item itself)
    ///
    /// # Examples
    /// ```rust
    /// // my_dependency/src/lib.rs
    /// fn foo() { ... }
    /// fn bar() { ... }
    /// fn baz() { ... }
    /// ```
    ///
    /// ```rust
    /// let fn_names =
    ///     path_lookup.children_items_at_path(syn::parse_quote!(my_dependency))?
    ///     .map(|f| f.sig.ident.to_string())
    ///     .collect_vec();
    ///
    /// assert_eq!(fn_names, vec!["foo".to_owned(), "bar".to_owned(), "baz".to_owned()]);
    /// ```
    fn children_items_at_path(
        &mut self,
        path: crate::Path,
        ordinal: usize,
    ) -> Result<impl Iterator<Item = AnyItemMut<'_>>, Self::Error>;

    /// Opens a path in the lookup's storage, inserting an item at the end of it.
    ///
    /// # Examples
    /// ```rust
    /// // my_dependency/src/lib.rs
    /// fn foo() { ... }
    /// ```
    ///
    /// path_lookup.insert_item_at_path(parse_quote!(my_dependency), parse_quote!(fn bar() { ... }))?;
    fn insert_item_at_path(
        &mut self,
        path: crate::Path,
        ordinal: usize,
        item: AnyItem,
    ) -> Result<(), Self::Error>;

    fn finish(&mut self) -> Result<(), Self::Error>;
}

pub struct ApplyCtx<P: PathLookup> {
    pub path_lookup: P,
    pub path_prefix: crate::Path,
}

impl<P: PathLookup> ApplyCtx<P> {
    #[must_use]
    pub fn new(path_lookup: P, path_prefix: crate::Path) -> Self {
        Self {
            path_lookup,
            path_prefix,
        }
    }

    #[must_use]
    pub fn finish(mut self) -> Result<P, P::Error> {
        self.path_lookup.finish()?;
        Ok(self.path_lookup)
    }
}
