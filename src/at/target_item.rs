use core::fmt::Display;

use gat_lending_iterator::LendingIterator;
use quote::ToTokens;
use serde::Deserialize;

use crate::Path;
use crate::path_lookup::AdditionalItemInfo;
use crate::path_lookup::ApplyCtx;
use crate::path_lookup::PathLookup;

#[derive(Debug, Clone, PartialEq)]
pub struct TargetItem {
    pub path: Path,
    pub ordinal: Ordinal,
}

#[derive(Debug, Copy, Clone, PartialEq, Deserialize, Default)]
#[serde(untagged)]
pub enum Ordinal {
    Specific(usize),
    #[serde(rename = "all")]
    All,
    #[default]
    #[serde(skip)]
    FailOnMultiple,
}

impl Ordinal {
    #[must_use]
    pub fn unwrap_specific(self) -> usize {
        match self {
            Self::Specific(n) => n,
            _ => panic!("Expected specific ordinal, found {self:?}"),
        }
    }
}

impl<'de> Deserialize<'de> for TargetItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged, deny_unknown_fields)]
        enum Either {
            Expanded {
                #[serde(
                    deserialize_with = "crate::serde::deserialize_one_syn",
                    alias = "target"
                )]
                path: crate::Path,
                #[serde(default)]
                ordinal: Ordinal,
            },
            Inline(#[serde(deserialize_with = "crate::serde::deserialize_one_syn")] crate::Path),
        }

        impl From<Either> for TargetItem {
            fn from(value: Either) -> Self {
                match value {
                    Either::Expanded { path, ordinal } => Self { path, ordinal },
                    Either::Inline(path) => Self {
                        path,
                        ordinal: Ordinal::default(),
                    },
                }
            }
        }

        Ok(Either::deserialize(deserializer)?.into())
    }
}

impl Display for TargetItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.path.to_token_stream(), self.ordinal)
    }
}

impl Display for Ordinal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Ordinal::FailOnMultiple => write!(f, "fail on multiple"),
            Ordinal::Specific(n) => write!(f, "#{n}"),
            Ordinal::All => write!(f, "all"),
        }
    }
}

impl TargetItem {
    pub fn lending_iter<'a, P: PathLookup>(self, ctx: &'a mut ApplyCtx<P>) -> LendingIter<'a, P> {
        LendingIter {
            ctx,
            current_ordinal: match self.ordinal {
                Ordinal::Specific(n) => n,
                _ => 0,
            },
            path: self,
        }
    }
}

pub struct LendingIter<'a, P: PathLookup> {
    ctx: &'a mut ApplyCtx<P>,
    path: TargetItem,
    current_ordinal: usize,
}

impl<'a, P: PathLookup> LendingIterator for LendingIter<'a, P> {
    type Item<'b>
        = Result<(&'b mut syn::Item, AdditionalItemInfo), P::Error>
    where
        Self: 'b;

    fn next(&mut self) -> Option<Self::Item<'_>> {
        let result = match self.path.ordinal {
            Ordinal::Specific(n) => {
                if n == self.current_ordinal {
                    Some(
                        self.ctx
                            .path_lookup
                            .item_at_path(self.path.path.clone(), self.current_ordinal),
                    )
                } else {
                    None
                }
            }
            Ordinal::All => Some(
                self.ctx
                    .path_lookup
                    .item_at_path(self.path.path.clone(), self.current_ordinal),
            ),
            Ordinal::FailOnMultiple => {
                if self.current_ordinal == 0 {
                    Some(
                        self.ctx
                            .path_lookup
                            .item_at_path(self.path.path.clone(), self.current_ordinal),
                    )
                } else {
                    match self
                        .ctx
                        .path_lookup
                        .item_at_path(self.path.path.clone(), self.current_ordinal)
                    {
                        Ok(_) => Some(Err(P::custom_err("Found multiple hits"))),
                        Err(_) => None,
                    }
                }
            }
        };
        self.current_ordinal += 1;
        result
    }
}
