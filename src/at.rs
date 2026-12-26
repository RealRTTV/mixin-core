use proc_macro2::Span;
use quote::format_ident;
use serde::Deserialize;
use serde::Deserializer;
use syn::Item;
use syn::ItemMod;
use syn::Token;
use syn::token::Brace;

use crate::PathExt;
use crate::apply_ctx::ApplyCtx;
use crate::at::err::AtError;
use crate::injectors::item::InjectorItem;
use crate::injectors::item::err::ApplyInjectorError;
use crate::path_lookup::AdditionalItemInfo;
use crate::path_lookup::PathLookup;
use crate::PathWithOrdinal;

#[derive(Debug, Clone)]
pub enum At {
    Head(AtHead),
    Tail(AtTail),
    Return(AtReturn),
    Invoke(AtInvoke),
    InvokeAssign(AtInvokeAssign),
}

#[derive(Debug, Clone, Deserialize)]
pub struct AtHead;

#[derive(Debug, Clone, Deserialize)]
pub struct AtTail;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct AtReturn {
    ordinal: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AtInvoke {
    #[serde(deserialize_with = "crate::serde::deserialize_one_syn")]
    target: syn::Ident,
    ordinal: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AtInvokeAssign {
    #[serde(deserialize_with = "crate::serde::deserialize_one_syn")]
    target: syn::Ident,
    ordinal: Option<usize>,
}

impl At {
    pub fn inject<P: PathLookup>(
        self,
        injector: InjectorItem,
        ctx: &mut ApplyCtx<P>,
    ) -> Result<(), ApplyInjectorError> {
        match self {
            At::Head(x) => x.inject(injector, ctx),
            At::Tail(x) => todo!(),
            At::Return(x) => todo!(),
            At::Invoke(x) => todo!(),
            At::InvokeAssign(x) => todo!(),
        }
    }
}

impl AtHead {
    fn inject<P: PathLookup>(
        self,
        injector: InjectorItem,
        ctx: &mut ApplyCtx<P>,
    ) -> Result<(), ApplyInjectorError> {
        for function_name in injector.functions().into_iter().cloned() {
            let (Item::Fn(item_fn), AdditionalItemInfo { parent_path }) = ctx
                .path_lookup
                .item_at_path(PathWithOrdinal { path: ctx.path_prefix.clone().concat(function_name.path.clone()), ordinal: function_name.ordinal })
                .map_err(|e| ApplyInjectorError::Lookup(e.to_string()))?
            else {
                return Err(ApplyInjectorError::At(AtError::CannotLocateTarget(
                    function_name.clone(),
                )));
            };
            injector.inject_at_head(item_fn)?;
            let mixins_module = ItemMod {
                attrs: vec![],
                vis: syn::Visibility::Inherited,
                unsafety: None,
                mod_token: Token![mod](Span::call_site()),
                ident: format_ident!("__mixin"),
                content: Some((Brace(Span::call_site()), vec![Item::Fn(injector.clone().into_injector_fn())])),
                semi: Some(Token![;](Span::call_site())),
            };
            ctx.path_lookup.insert_item_at_path(parent_path, Item::Mod(mixins_module))
                .map_err(|e| ApplyInjectorError::Insert(e.to_string()))?;
        }
        Ok(())
    }
}

impl<'de> Deserialize<'de> for At {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<At, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        enum InlineAt {
            Head,
            Tail,
            Return,
        }

        #[derive(Debug, Clone, Deserialize)]
        #[serde(
            deny_unknown_fields,
            tag = "value",
            rename_all = "SCREAMING_SNAKE_CASE"
        )]
        enum NormalAt {
            Head(AtHead),
            Tail(AtTail),
            Return(AtReturn),
            Invoke(AtInvoke),
            InvokeAssign(AtInvokeAssign),
        }
    
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Untagged {
            Inline(InlineAt),
            Normal(NormalAt),
        }
    
        impl From<InlineAt> for At {
            fn from(value: InlineAt) -> Self {
                match value {
                    InlineAt::Head => Self::Head(AtHead),
                    InlineAt::Tail => Self::Tail(AtTail),
                    InlineAt::Return => Self::Return(AtReturn::default()),
                }
            }
        }

        impl From<NormalAt> for At {
            fn from(value: NormalAt) -> Self {
                match value {
                    NormalAt::Head(x) => Self::Head(x),
                    NormalAt::Tail(x) => Self::Tail(x),
                    NormalAt::Return(x) => Self::Return(x),
                    NormalAt::Invoke(x) => Self::Invoke(x),
                    NormalAt::InvokeAssign(x) => Self::InvokeAssign(x),
                }
            }
        }
    
        impl From<Untagged> for At {
            fn from(value: Untagged) -> Self {
                match value {
                    Untagged::Inline(inline_at) => inline_at.into(),
                    Untagged::Normal(at) => at.into(),
                }
            }
        }
    
        Ok(Untagged::deserialize(deserializer)?.into())
    }
}

pub mod err {
    use quote::ToTokens;
    use thiserror::Error;

use crate::PathWithOrdinal;

    #[derive(Debug, Error)]
    pub enum AtError {
        #[error("Cannot locate target item `{0}`")]
        CannotLocateTarget(PathWithOrdinal),
    }
}
