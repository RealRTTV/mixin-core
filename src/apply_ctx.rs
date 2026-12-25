use proc_macro2::Span;
use quote::format_ident;
use syn::Item;
use syn::ItemMod;
use syn::Token;
use syn::token::Brace;

use crate::Path;
use crate::path_lookup::PathLookup;

pub struct ApplyCtx<P: PathLookup> {
    pub path_lookup: P,
    pub mixins: Vec<(Path, Item)>,
    pub path_prefix: Path,
}

impl<P: PathLookup> ApplyCtx<P> {
    #[must_use]
    pub fn new(path_lookup: P, path_prefix: Path) -> Self {
        Self {
            path_lookup,
            mixins: vec![],
            path_prefix,
        }
    }

    #[must_use]
    pub fn finish(mut self) -> Result<P, P::Error> {
        for (path, mixin) in self.mixins {
            let mixins_module = ItemMod {
                attrs: vec![],
                vis: syn::Visibility::Inherited,
                unsafety: None,
                mod_token: Token![mod](Span::call_site()),
                ident: format_ident!("__mixin"),
                content: Some((Brace(Span::call_site()), vec![mixin])),
                semi: Some(Token![;](Span::call_site())),
            };
            self.path_lookup.insert_item_at_path(path, Item::Mod(mixins_module))?;
        }
        self.path_lookup.save_files()?;
        Ok(self.path_lookup)
    }
}
