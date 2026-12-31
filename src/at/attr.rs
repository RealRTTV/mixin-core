use serde::Deserialize;
use serde::Deserializer;

use crate::at::head::AtHead;
use crate::ctx::ApplyCtx;
use crate::err::ApplyInjectorError;
use crate::injectors::item::InjectorItem;
use crate::path_lookup::PathLookup;

#[derive(Debug, Clone)]
pub enum At {
    Head(AtHead),
    // Tail(AtTail),
    // Return(AtReturn),
    // Invoke(AtInvoke),
    // InvokeAssign(AtInvokeAssign),
}

// #[derive(Debug, Clone, Deserialize)]
// pub(crate) struct AtTail;
//
// #[derive(Debug, Clone, Deserialize, Default)]
// pub(crate) struct AtReturn {
//     ordinal: Option<usize>,
// }
//
// #[derive(Debug, Clone, Deserialize)]
// pub(crate) struct AtInvoke(PathWithOrdinal);
//
// #[derive(Debug, Clone, Deserialize)]
// pub(crate) struct AtInvokeAssign(PathWithOrdinal);

impl At {
    pub(crate) fn inject<P: PathLookup>(
        self,
        injector: InjectorItem,
        ctx: &mut ApplyCtx<P>,
    ) -> Result<(), ApplyInjectorError> {
        match self {
            Self::Head(x) => x.inject(injector, ctx),
            // Self::Tail(x) => todo!(),
            // Self::Return(x) => todo!(),
            // Self::Invoke(x) => todo!(),
            // Self::InvokeAssign(x) => todo!(),
        }
    }
}

impl<'de> Deserialize<'de> for At {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        enum InlineAt {
            Head,
            // Tail,
            // Return,
        }

        #[derive(Debug, Clone, Deserialize)]
        #[serde(
            deny_unknown_fields,
            tag = "value",
            rename_all = "SCREAMING_SNAKE_CASE"
        )]
        enum NormalAt {
            Head(AtHead),
            // Tail(AtTail),
            // Return(AtReturn),
            // Invoke(AtInvoke),
            // InvokeAssign(AtInvokeAssign),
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
                    // InlineAt::Tail => Self::Tail(AtTail),
                    // InlineAt::Return => Self::Return(AtReturn::default()),
                }
            }
        }

        impl From<NormalAt> for At {
            fn from(value: NormalAt) -> Self {
                match value {
                    NormalAt::Head(x) => Self::Head(x),
                    // NormalAt::Tail(x) => Self::Tail(x),
                    // NormalAt::Return(x) => Self::Return(x),
                    // NormalAt::Invoke(x) => Self::Invoke(x),
                    // NormalAt::InvokeAssign(x) => Self::InvokeAssign(x),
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
