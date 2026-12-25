use serde::Deserialize;
use serde::Deserializer;
use syn::Item;

use crate::apply_ctx::ApplyCtx;
use crate::at::err::AtError;
use crate::injectors::item::InjectorItem;
use crate::injectors::item::err::ApplyInjectorError;
use crate::path::PathExt;
use crate::path_lookup::PathLookup;

#[derive(Debug, Clone, Deserialize)]
#[serde(
    deny_unknown_fields,
    tag = "value",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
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
            let Item::Fn(item_fn) = ctx
                .path_lookup
                .item_at_path(ctx.path_prefix.clone().concat(function_name.clone()))
                .map_err(|e| ApplyInjectorError::PathLookup(e.to_string()))?
            else {
                return Err(ApplyInjectorError::At(AtError::CannotLocateTarget(
                    function_name.clone(),
                )));
            };
            injector.inject_at_head(item_fn)?;
            ctx.mixins.push((
                function_name.parent().expect("Function name was not empty"),
                Item::Fn(injector.clone().into_injector_fn()),
            ));
        }
        Ok(())
    }
}

pub fn deserialize_at<'de, D: Deserializer<'de>>(deserializer: D) -> Result<At, D::Error> {
    #[derive(Deserialize)]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    enum InlineAt {
        Head,
        Tail,
        Return,
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Untagged {
        Inline(InlineAt),
        At(At),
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

    impl From<Untagged> for At {
        fn from(value: Untagged) -> Self {
            match value {
                Untagged::Inline(inline_at) => inline_at.into(),
                Untagged::At(at) => at,
            }
        }
    }

    Ok(Untagged::deserialize(deserializer)?.into())
}

pub mod err {
    use quote::ToTokens;
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum AtError {
        #[error("Cannot locate target item `{}`", .0.to_token_stream())]
        CannotLocateTarget(syn::Path),
    }
}
