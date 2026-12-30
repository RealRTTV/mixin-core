use log::warn;
use proc_macro2::Span;
use serde::Deserialize;
use syn::ExprAsync;
use syn::ExprClosure;
use syn::ImplItem;
use syn::ImplItemFn;
use syn::Item;
use syn::ItemConst;
use syn::ItemFn;
use syn::ItemMod;
use syn::ItemStatic;
use syn::Token;
use syn::TraitItem;
use syn::TraitItemFn;
use syn::parse_quote;
use syn::token::Brace;

use crate::ctx::ApplyCtx;
use crate::err::ApplyInjectorError;
use crate::injectors::item::InjectorItem;
use crate::path_lookup::PathLookup;
use crate::syn::AnyItem;
use crate::syn::AnyItemMut;
use crate::syn::PathExt;
use crate::syn::into_block_expr;

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct AtHead;

impl AtHead {
    pub(crate) fn inject<P: PathLookup>(
        self,
        injector: InjectorItem,
        ctx: &mut ApplyCtx<P>,
    ) -> Result<(), ApplyInjectorError> {
        for path in injector.functions().into_iter().cloned() {
            let path = ctx.path_prefix.clone().concat(path);

            let mixin_mod_name = ctx
                .find_mixin_mod_name(&path)
                .map_err(|e| ApplyInjectorError::Lookup(e.to_string()))?;

            let block = match ctx
                .path_lookup
                .item_at_path(&path)
                .map_err(|e| ApplyInjectorError::Lookup(e.to_string()))?
            {
                AnyItemMut::Item(Item::Fn(ItemFn { block, .. })) => block.as_mut(),
                AnyItemMut::Item(Item::Const(ItemConst { expr, .. })) => {
                    &mut into_block_expr(expr).block
                }
                AnyItemMut::Item(Item::Static(ItemStatic { expr, .. })) => {
                    &mut into_block_expr(expr).block
                }
                AnyItemMut::Trait(TraitItem::Fn(TraitItemFn {
                    default: Some(block),
                    ..
                })) => block,
                AnyItemMut::Impl(ImplItem::Fn(ImplItemFn { block, .. })) => block,
                AnyItemMut::Closure(ExprClosure { body, .. }) => {
                    &mut into_block_expr(body.as_mut()).block
                },
                AnyItemMut::Async(ExprAsync { block, .. }) => block,
                item => {
                    warn!("Attempted to inject in an unknown item: {item:#?}");
                    continue;
                }
            };

            injector.inject_at_head(block, &mixin_mod_name)?;
            let mixins_module = ItemMod {
                attrs: vec![parse_quote!(#[allow(dead_code)])],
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
