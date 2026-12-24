use serde::{Deserialize, Deserializer};
use syn::{Item, ItemFn};

use crate::{apply_ctx::ApplyCtx, at::err::AtError, injectors::item::{InjectorItem, err::ApplyInjectorError}};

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

fn find_fn_named(file: &mut syn::File, name: syn::Ident) -> Option<&mut ItemFn> {
    for item in &mut file.items {
        if let Item::Fn(item_fn) = item && item_fn.sig.ident == name {
            return Some(item_fn)
        }
    }
    None
}

impl At {
    pub fn inject(self, injector: InjectorItem, ctx: &mut ApplyCtx) -> Result<(), ApplyInjectorError> {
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
    fn inject(self, injector: InjectorItem, ctx: &mut ApplyCtx) -> Result<(), ApplyInjectorError> {
        for function_name in injector.functions().into_iter().cloned() {
            let item_fn = find_fn_named(&mut ctx.file, function_name.clone()).ok_or(AtError::CannotLocateTarget(function_name))?;
            injector.inject_at_head(item_fn)?;
        }
        ctx.mixins.push(Item::Fn(injector.into_injector_fn()));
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
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum AtError {
        #[error("Cannot locate target item `{0}`")]
        CannotLocateTarget(syn::Ident),
    }
}
