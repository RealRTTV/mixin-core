use core::error::Error;
use core::fmt::Display;

use crate::syn::AnyItem;
use crate::syn::AnyItemMut;

pub trait PathLookup {
    type Error: Error;

    fn custom_err(msg: impl Display) -> Self::Error;

    /// Opens a path in the lookup's storage, returning the item associated with that path.
    ///
    /// # Examples
    /// ```ignore
    /// // my_dependency/src/lib.rs
    /// fn main() { ... }
    /// ```
    ///
    /// ```ignore
    /// let main_function = path_lookup.item_at_path(syn::parse_quote!(my_dependency::main))?;
    /// ```
    ///
    /// Will fail if the path
    fn item_at_path(&mut self, path: &crate::syn::Path) -> Result<AnyItemMut<'_>, Self::Error>;

    /// Opens a path in the lookup's storage, returning an iterator of the siblings to an item (including the item itself)
    ///
    /// # Examples
    /// ```ignore
    /// // my_dependency/src/lib.rs
    /// fn foo() { ... }
    /// fn bar() { ... }
    /// fn baz() { ... }
    /// ```
    ///
    /// ```ignore
    /// let fn_names =
    ///     path_lookup.children_items_at_path(syn::parse_quote!(my_dependency))?
    ///     .map(|f| f.sig.ident.to_string())
    ///     .collect_vec();
    ///
    /// assert_eq!(fn_names, vec!["foo".to_owned(), "bar".to_owned(), "baz".to_owned()]);
    /// ```
    fn children_items_at_path(
        &mut self,
        path: &crate::syn::Path,
    ) -> Result<impl Iterator<Item = AnyItemMut<'_>>, Self::Error>;

    /// Opens a path in the lookup's storage, inserting an item at the end of it.
    ///
    /// # Examples
    /// ```ignore
    /// // my_dependency/src/lib.rs
    /// fn foo() { ... }
    ///
    /// path_lookup.insert_item_at_path(parse_quote!(my_dependency), parse_quote!(fn bar() { ... }))?;
    /// ```
    fn insert_item_at_path(
        &mut self,
        path: crate::syn::Path,
        item: AnyItem,
    ) -> Result<(), Self::Error>;

    fn finish(&mut self) -> Result<(), Self::Error>;
}
