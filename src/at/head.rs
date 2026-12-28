use gat_lending_iterator::LendingIterator;
use proc_macro2::Span;
use quote::format_ident;
use serde::Deserialize;
use syn::ImplItem;
use syn::ImplItemFn;
use syn::Item;
use syn::ItemFn;
use syn::ItemMod;
use syn::Token;
use syn::token::Brace;

use crate::AnyItem;
use crate::AnyItemMut;
use crate::PathExt;
use crate::injectors::item::InjectorItem;
use crate::injectors::item::err::ApplyInjectorError;
use crate::path_lookup::AdditionalItemInfo;
use crate::path_lookup::ApplyCtx;
use crate::path_lookup::PathLookup;

#[derive(Debug, Clone, Deserialize)]
pub struct AtHead;

impl AtHead {
    pub(crate) fn inject<P: PathLookup>(
        self,
        injector: InjectorItem,
        ctx: &mut ApplyCtx<P>,
    ) -> Result<(), ApplyInjectorError> {
        for mut target_item in injector.functions().into_iter().cloned() {
            let mut mixins = Vec::new();

            target_item.path = ctx.path_prefix.clone().concat(target_item.path);

            let mut lending_iter = target_item.clone().lending_iter(ctx);
            while let Some(result) = lending_iter.next() {
                let ((block, vis, sig, modifiers), AdditionalItemInfo { path_ordinal }) =
                    match result.map_err(|e| ApplyInjectorError::Lookup(e.to_string()))? {
                        (
                            AnyItemMut::Item(Item::Fn(ItemFn {
                                block,
                                vis,
                                sig,
                                modifiers,
                                ..
                            })),
                            aii,
                        ) => ((block.as_mut(), vis, sig, modifiers), aii),
                        (
                            AnyItemMut::Impl(ImplItem::Fn(ImplItemFn {
                                block,
                                vis,
                                sig,
                                modifiers,
                                ..
                            })),
                            aii,
                        ) => ((block, vis, sig, modifiers), aii),
                        _ => continue, // todo: consider warning if it matched a non-capable item
                    };

                injector.inject_at_head(block, vis, sig, modifiers)?;
                let mixins_module = ItemMod {
                    attrs: vec![],
                    vis: syn::Visibility::Inherited,
                    unsafety: None,
                    mod_token: Token![mod](Span::call_site()),
                    ident: format_ident!("__mixin"),
                    content: Some((
                        Brace(Span::call_site()),
                        vec![Item::Fn(injector.clone().into_injector_fn())],
                    )),
                    semi: Some(Token![;](Span::call_site())),
                };

                mixins.push((
                    target_item.path.clone(),
                    path_ordinal,
                    mixins_module,
                ));
            }

            for (path, ordinal, mixins_module) in mixins {
                ctx.path_lookup
                    .insert_item_at_path(path, ordinal, AnyItem::Item(Item::Mod(mixins_module)))
                    .map_err(|e| ApplyInjectorError::Insert(e.to_string()))?;
            }
        }
        Ok(())
    }
}
