use serde::Deserialize;
use serde::Deserializer;

use crate::at::before_stmt::AtStatement;
use crate::at::head::AtHead;
use crate::ctx::ApplyCtx;
use crate::err::ApplyInjectorError;
use crate::injectors::item::InjectorItem;
use crate::path_lookup::PathLookup;

#[derive(Debug, Clone)]
pub enum At {
    Head(AtHead),
    Statement(Box<AtStatement>),
}

impl At {
    pub(crate) fn inject<P: PathLookup>(
        self,
        injector: InjectorItem,
        ctx: &mut ApplyCtx<P>,
    ) -> Result<(), ApplyInjectorError> {
        match self {
            Self::Head(x) => x.inject(injector, ctx),
            Self::Statement(x) => x.inject(injector, ctx),
        }
    }
}

impl<'de> Deserialize<'de> for At {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        enum InlineAt {
            Head,
        }

        #[derive(Debug, Clone, Deserialize)]
        #[serde(
            deny_unknown_fields,
            tag = "value",
            rename_all = "SCREAMING_SNAKE_CASE"
        )]
        enum NormalAt {
            Head(AtHead),
            Statement(Box<AtStatement>),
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
                }
            }
        }

        impl From<NormalAt> for At {
            fn from(value: NormalAt) -> Self {
                match value {
                    NormalAt::Head(x) => Self::Head(x),
                    NormalAt::Statement(x) => Self::Statement(x),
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

#[derive(Copy, Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Shift {
    #[default]
    Before = 0,
    After = 1,
}
