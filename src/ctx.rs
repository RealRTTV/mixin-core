use quote::format_ident;
use syn::Item;

use crate::AnyItemRef;
use crate::path_lookup::PathLookup;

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

    #[must_use]
    pub fn find_mixin_mod_name(&mut self, path: &crate::Path) -> Result<syn::Ident, P::Error> {
        /// Gives the [`syn::Ident`] corresponding to name it registers for it's path in the Rust namespace, ex: `struct Foo {}` => `"foo"`.
        /// 
        /// Note: this does not include items like `use`.
        #[must_use]
        fn get_namespace_ident(item: AnyItemRef<'_>) -> Option<&syn::Ident> {
            Some(match item {
                AnyItemRef::File(_) => return None, // what has child of file?
                AnyItemRef::Item(item) => match item {
                    Item::Const(i) => &i.ident,
                    Item::Enum(i) => &i.ident,
                    Item::ExternCrate(i) => &i.ident,
                    Item::Fn(i) => &i.sig.ident,
                    Item::ForeignMod(_) => return None, // todo
                    Item::Impl(_) => return None,
                    Item::Macro(_) => return None,
                    Item::Mod(i) => &i.ident,
                    Item::Static(i) => &i.ident,
                    Item::Struct(i) => &i.ident,
                    Item::Trait(i) => &i.ident,
                    Item::TraitAlias(i) => &i.ident,
                    Item::Type(i) => &i.ident,
                    Item::Union(i) => &i.ident,
                    Item::Use(_) => return None, // will shadow the use statement on module creation, no headache necessary
                    Item::Verbatim(_) => return None,
                    _ => return None,
                },
                AnyItemRef::Trait(_) => return None, // cannot register a module in a trait
                AnyItemRef::Impl(_) => return None, // cannot register a module in a trait impl
            })
        }
        
        let items = self.path_lookup.children_items_at_path(path)?.filter_map(|it| get_namespace_ident(it.into_ref())).collect::<Vec<&syn::Ident>>();
        for suffix in 0_usize.. {
            let name = format_ident!("__mixincore_injectormixin_num_{suffix}");
            if !items.contains(&&name) {
                return Ok(name);
            }
        }
        unreachable!("For loop is effectively infinite")
    }
}
