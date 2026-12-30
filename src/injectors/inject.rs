use proc_macro2::Span;
use proc_macro2::TokenStream;
use serde::Deserialize;
use syn::Block;
use syn::FnModifiers;
use syn::Ident;
use syn::ItemFn;
use syn::Signature;
use syn::Token;
use syn::Visibility;
use syn::parse_quote;

use crate::at::attr::At;
use crate::err;
use crate::err::ApplyInjectError;
use crate::err::ParseInjectError;
use crate::injectors::item::InjectorItem;
use crate::injectors::item::InjectorItemTrait;
use crate::serde::from_tokens;

#[derive(Debug, Clone)]
pub struct InjectInjector {
    item_fn: syn::ItemFn,

    target_functions: Vec<crate::Path>,
    at: At,
    // failsoft: bool,
    priority: i32,
}

impl InjectorItemTrait for InjectInjector {
    const IDENT: &str = "inject";

    type ParseError = err::ParseInjectError;

    fn parse_from_fn(
        item_fn: syn::ItemFn,
        attribute_contents: TokenStream,
    ) -> Result<Self, Self::ParseError>
    where
        Self: Sized,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct InjectAttribute {
            #[serde(
                rename = "function",
                deserialize_with = "crate::serde::deserialize_one_or_more_syn"
            )]
            target_functions: Vec<crate::Path>,
            at: At,
            // #[serde(default)]
            // failsoft: bool,
            #[serde(default)]
            priority: i32,
        }

        let InjectAttribute {
            target_functions,
            at,
            /*failsoft, */ priority,
        } = from_tokens(attribute_contents).map_err(ParseInjectError::InvalidAttribute)?;

        Ok(Self {
            item_fn,
            target_functions,
            at,
            // failsoft,
            priority,
        })
    }

    fn priority(&self) -> i32 {
        self.priority
    }

    fn at(&self) -> &At {
        &self.at
    }

    fn functions(&self) -> &[crate::Path] {
        &self.target_functions
    }

    type ApplyError = ApplyInjectError;

    fn inject_at_head(
        &self,
        block: &mut Block,
        _vis: &Visibility,
        _sig: &Signature,
        _modifiers: &FnModifiers,
        mixin_mod_name: &Ident,
    ) -> Result<(), Self::ApplyError> {
        let name = &self.item_fn.sig.ident;
        block.stmts.insert(
            0,
            parse_quote! {
                #mixin_mod_name::#name();
            },
        );
        Ok(())
    }

    fn into_injector_fn(&self) -> ItemFn {
        let mut item_fn = self.item_fn.clone();
        
        item_fn
            .attrs
            .retain(|attr| !InjectorItem::is_injector_attr(attr));
        item_fn.vis = syn::Visibility::Public(Token![pub](Span::call_site()));
        item_fn
    }
}
