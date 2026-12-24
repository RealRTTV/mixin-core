use proc_macro2::Span;
use quote::format_ident;
use syn::{File, Item, ItemMod, Token, token::Brace};

pub struct ApplyCtx {
    pub file: File,
    pub mixins: Vec<Item>,
}

impl ApplyCtx {
    #[must_use]
    pub fn new(file: File) -> Self {
        Self {
            file,
            mixins: vec![],
        }
    }

    #[must_use]
    pub fn into_file(mut self) -> File {
        let mixins_module = ItemMod {
            attrs: vec![],
            vis: syn::Visibility::Inherited,
            unsafety: None,
            mod_token: Token![mod](Span::call_site()),
            ident: format_ident!("__mixin"),
            content: Some((Brace(Span::call_site()), self.mixins)),
            semi: Some(Token![;](Span::call_site())),
        };
        self.file.items.push(Item::Mod(mixins_module));
        self.file
    }
}
