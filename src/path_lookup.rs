use std::error::Error;

use syn::{Ident, Item, PathSegment};

pub trait PathLookup {
    type Error: Error;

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
    fn item_at_path(&mut self, path: syn::Path) -> Result<&mut syn::Item, Self::Error>;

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
    fn children_items_at_path(&mut self, path: syn::Path) -> Result<impl Iterator<Item=&mut syn::Item>, Self::Error>;

    /// Opens a path in the lookup's storage, inserting an item at the end of it.
    /// 
    /// # Examples
    /// ```rust
    /// // my_dependency/src/lib.rs
    /// fn foo() { ... }
    /// ```
    /// 
    /// path_lookup.insert_item_at_path(parse_quote!(my_dependency), parse_quote!(fn bar() { ... }))?;
    fn insert_item_at_path(&mut self, path: syn::Path, item: syn::Item) -> Result<(), Self::Error>;

    fn save_files(&mut self) -> Result<(), Self::Error>;
}
