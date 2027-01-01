use core::num::NonZero;

use log::warn;
use proc_macro2::Span;
use proc_macro2::TokenStream;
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

use crate::at::attr::Shift;
use crate::ctx::ApplyCtx;
use crate::err::ApplyInjectorError;
use crate::injectors::item::InjectorItem;
use crate::path_lookup::PathLookup;
use crate::syn::AnyItemMut;
use crate::syn::MatchesExt;
use crate::syn::PathExt;
use crate::syn::into_block_expr;
use crate::syn::into_block_expr_with_label;

#[derive(Debug, Clone, Deserialize)]
pub struct AtStatement {
    #[serde(deserialize_with = "crate::serde::deserialize_one_syn")]
    target: Stmt,
    ordinal: Option<NonZero<usize>>,
    #[serde(default)]
    shift: Shift,
}

impl AtStatement {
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

            let (block, return_prefix): (&mut Block, TokenStream) = match ctx
                .path_lookup
                .item_at_path(&path)
                .map_err(|e| ApplyInjectorError::Lookup(e.to_string()))?
            {
                AnyItemMut::Item(Item::Fn(ItemFn { block, .. })) => (block, quote! { return }),
                AnyItemMut::Trait(TraitItem::Fn(TraitItemFn {
                    default: Some(block),
                    ..
                }))
                | AnyItemMut::Impl(ImplItem::Fn(ImplItemFn { block, .. }))
                | AnyItemMut::Async(ExprAsync { block, .. }) => (block, quote! { return }),
                AnyItemMut::Item(
                    Item::Const(ItemConst { expr, .. }) | Item::Static(ItemStatic { expr, .. }),
                ) => {
                    let label = format_ident!("{mixin_mod_name}_label");
                    let (block, label) = into_block_expr_with_label(
                        expr,
                        Lifetime {
                            apostrophe: label.span(),
                            ident: label,
                        },
                    );
                    (&mut block.block, quote! { break #label })
                }
                AnyItemMut::Closure(ExprClosure { body: expr, .. }) => {
                    let block = into_block_expr(expr);
                    (&mut block.block, quote! { return })
                }
                item => {
                    warn!("Attempted to inject in an unknown item: {item:#?}");
                    continue;
                }
            };

            let stmt = injector.inject_into_stmt(&mixin_mod_name, return_prefix)?;
            let mut next_ordinal = const { NonZero::<usize>::new(1).unwrap() };
            
            crate::syn::iter_block(block, &mut |block: &mut Block, idx: usize| {
                let sample = &block.stmts[idx];
                if self.target.matches(sample) {
                    let curr_ordinal = next_ordinal;
                    next_ordinal = next_ordinal.saturating_add(1);

                    if self.ordinal.is_none_or(|ordinal| curr_ordinal == ordinal) {
                        block.stmts.insert(idx + self.shift as usize, stmt.clone());
                        idx + 1
                    } else {
                        idx
                    }
                } else {
                    idx
                }
            });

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
