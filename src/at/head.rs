use gat_lending_iterator::LendingIterator;
use proc_macro2::Span;
use quote::format_ident;
use serde::Deserialize;
use syn::Item;
use syn::ItemMod;
use syn::Token;
use syn::token::Brace;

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

            let mut lending_iter = target_item.lending_iter(ctx);
            while let Some(result) = lending_iter.next() {
                // todo: consider warning if it matched a non-capable item
                let (
                    Item::Fn(item_fn),
                    AdditionalItemInfo {
                        parent_path,
                        parent_path_ordinal,
                    },
                ) = result.map_err(|e| ApplyInjectorError::Lookup(e.to_string()))?
                else {
                    continue;
                };

                injector.inject_at_head(item_fn)?;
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

                mixins.push((parent_path, parent_path_ordinal, mixins_module));
            }

            for (parent_path, parent_path_ordinal, mixins_module) in mixins {
                ctx.path_lookup
                    .insert_item_at_path(parent_path, parent_path_ordinal, Item::Mod(mixins_module))
                    .map_err(|e| ApplyInjectorError::Insert(e.to_string()))?;
            }
        }
        Ok(())
    }
}
