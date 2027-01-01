use log::warn;
use proc_macro2::Span;
use quote::format_ident;
use quote::quote;
use serde::Deserialize;
use syn::Block;
use syn::ExprAsync;
use syn::ExprClosure;
use syn::ImplItem;
use syn::ImplItemFn;
use syn::Item;
use syn::ItemConst;
use syn::ItemFn;
use syn::ItemMod;
use syn::ItemStatic;
use syn::Lifetime;
use syn::Stmt;
use syn::Token;
use syn::TraitItem;
use syn::TraitItemFn;
use syn::parse_quote;
use syn::token::Brace;

use crate::ctx::ApplyCtx;
use crate::err::ApplyInjectorError;
use crate::injectors::item::InjectorItem;
use crate::path_lookup::PathLookup;
use crate::syn::AnyItemMut;
use crate::syn::PathExt;
use crate::syn::into_block_expr_with_label;

#[derive(Debug, Clone, Deserialize)]
pub struct AtHead;

impl AtHead {
    pub(crate) fn inject<P: PathLookup>(
        self,
        injector: InjectorItem,
        ctx: &mut ApplyCtx<P>,
    ) -> Result<(), ApplyInjectorError> {
        for path in injector.items().iter().cloned() {
            let path = ctx.path_prefix.clone().concat(path);

            let mixin_mod_name = ctx
                .find_mixin_mod_name(&path)
                .map_err(|e| ApplyInjectorError::Lookup(e.to_string()))?;

            let block: &mut Block = match ctx
                .path_lookup
                .item_at_path(&path)
                .map_err(|e| ApplyInjectorError::Lookup(e.to_string()))?
            {
                AnyItemMut::Item(Item::Fn(ItemFn { block, .. })) => {
                    let stmt = injector.inject_into_stmt(&mixin_mod_name, quote! { return })?;
                    block.stmts.insert(0, stmt);
                    block.as_mut()
                }
                AnyItemMut::Trait(TraitItem::Fn(TraitItemFn {
                    default: Some(block),
                    ..
                }))
                | AnyItemMut::Impl(ImplItem::Fn(ImplItemFn { block, .. }))
                | AnyItemMut::Async(ExprAsync { block, .. }) => {
                    let stmt = injector.inject_into_stmt(&mixin_mod_name, quote! { return })?;
                    block.stmts.insert(0, stmt);
                    block
                }
                AnyItemMut::Item(
                    Item::Const(ItemConst { expr, .. }) | Item::Static(ItemStatic { expr, .. }),
                ) => {
                    let label = format_ident!("{mixin_mod_name}_label");
                    let (block, label) = into_block_expr_with_label(expr, Lifetime { apostrophe: label.span(), ident: label });
                    let stmt = injector.inject_into_stmt(&mixin_mod_name, quote! { break #label })?;
                    block.block.stmts.insert(0, stmt);
                    &mut block.block
                }
                AnyItemMut::Closure(ExprClosure { body, .. }) => {
                    &mut injector.inject_before_expr(body, &mixin_mod_name, quote! { return })?.block
                }
                item => {
                    warn!("Attempted to inject in an unknown item: {item:#?}");
                    continue;
                }
            };

            let mixins_module = ItemMod {
                attrs: vec![parse_quote!(#[allow(dead_code)])],
                vis: syn::Visibility::Inherited,
                unsafety: None,
                mod_token: Token![mod](Span::call_site()),
                ident: mixin_mod_name,
                content: Some((
                    Brace(Span::call_site()),
                    vec![Item::Fn(injector.injector_fn())],
                )),
                semi: Some(Token![;](Span::call_site())),
            };

            block.stmts.insert(0, Stmt::Item(Item::Mod(mixins_module)));
        }
        Ok(())
    }
}
