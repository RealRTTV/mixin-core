use proc_macro2::Span;
use serde::Deserialize;
use syn::ImplItem;
use syn::ImplItemFn;
use syn::Item;
use syn::ItemFn;
use syn::ItemMod;
use syn::Token;
use syn::TraitItem;
use syn::TraitItemFn;
use syn::Visibility;
use syn::token::Brace;

use crate::AnyItem;
use crate::AnyItemMut;
use crate::PathExt;
use crate::ctx::ApplyCtx;
use crate::err::ApplyInjectorError;
use crate::injectors::item::InjectorItem;
use crate::path_lookup::PathLookup;

#[derive(Debug, Clone, Deserialize)]
pub struct AtHead;

impl AtHead {
    pub(crate) fn inject<P: PathLookup>(
        self,
        injector: InjectorItem,
        ctx: &mut ApplyCtx<P>,
    ) -> Result<(), ApplyInjectorError> {
        for path in injector.functions().into_iter().cloned() {
            let path = ctx.path_prefix.clone().concat(path);

            let mixin_mod_name = ctx.find_mixin_mod_name(&path).map_err(|e| ApplyInjectorError::Lookup(e.to_string()))?;

            let (block, vis, sig, modifiers) = match ctx
                .path_lookup
                .item_at_path(&path)
                .map_err(|e| ApplyInjectorError::Lookup(e.to_string()))?
            {
                AnyItemMut::Item(Item::Fn(ItemFn {
                    block,
                    vis,
                    sig,
                    modifiers,
                    ..
                })) => (block.as_mut(), &*vis, &*sig, &*modifiers),
                AnyItemMut::Trait(TraitItem::Fn(TraitItemFn {
                    default: Some(block),
                    sig,
                    modifiers,
                    ..
                })) => (block, &Visibility::Inherited, &*sig, &*modifiers),
                AnyItemMut::Impl(ImplItem::Fn(ImplItemFn {
                    block,
                    vis,
                    sig,
                    modifiers,
                    ..
                })) => (block, &*vis, &*sig, &*modifiers),
                _ => continue, // todo: consider warning if it matched a non-capable item
            };

            injector.inject_at_head(block, vis, sig, modifiers, &mixin_mod_name)?;
            let mixins_module = ItemMod {
                attrs: vec![],
                vis: syn::Visibility::Inherited,
                unsafety: None,
                mod_token: Token![mod](Span::call_site()),
                ident: mixin_mod_name,
                content: Some((
                    Brace(Span::call_site()),
                    vec![Item::Fn(injector.into_injector_fn())],
                )),
                semi: Some(Token![;](Span::call_site())),
            };

            ctx.path_lookup
                .insert_item_at_path(path, AnyItem::Item(Item::Mod(mixins_module)))
                .map_err(|e| ApplyInjectorError::Insert(e.to_string()))?;
        }
        Ok(())
    }
}
