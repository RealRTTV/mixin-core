use core::fmt::Display;

use derive_quote_to_tokens::ToTokens;
use derive_syn_parse::Parse;
use quote::ToTokens;
use serde::Deserialize;
use syn::Token;
use syn::ext::IdentExt;
use syn::parse::ParseStream;
use syn::punctuated::Punctuated;
use syn::token::PathSep;

#[derive(Debug, Clone, PartialEq)]
pub struct PathWithOrdinal {
    pub path: Path,
    pub ordinal: usize,
}

#[derive(Debug, Clone, PartialEq, Parse, ToTokens)]
pub struct Path {
    pub leading_colon: Option<syn::Token![::]>,
    #[call(Punctuated::parse_terminated)]
    pub segments: Punctuated<PathSegment, syn::Token![::]>,
}

#[derive(Default, ToTokens, Clone, PartialEq)]
pub struct PathSepWrapper(PathSep);

impl syn::parse::Parse for PathSepWrapper {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Ok(Self(dbg!(input.parse::<Token![::]>())?))
    }
}

impl core::fmt::Debug for PathSepWrapper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        core::fmt::Debug::fmt(&self.0, f)
    }
}

#[derive(Debug, Clone, PartialEq, Parse, ToTokens)]
pub enum PathSegment {
    #[peek(Token![<], name = "<Foo as Bar>")]
    Type(TypePathSegment),
    #[peek_with(|i: ParseStream| i.peek(syn::Ident) || i.peek(syn::Token![_]), name = "Foo")]
    Typical(#[call(parse_regular_path_segment)] syn::PathSegment),
}

#[derive(Debug, Clone, PartialEq, Parse, ToTokens)]
pub struct TypePathSegment {
    pub lt: Token![<],
    pub type_: Box<syn::Type>,
    pub as_token: Option<Token![as]>,
    #[parse_if(as_token.is_some())]
    pub trait_: Option<Box<syn::Path>>,
    pub gt: Token![>],
}

/// Stolen from syn because of an edge case with `baz::<Foo as Bar>` being parsed as `baz<Foo as Bar>`
fn parse_regular_path_segment(input: ParseStream) -> syn::Result<syn::PathSegment> {
    if input.peek(Token![super])
        || input.peek(Token![self])
        || input.peek(Token![crate])
        || input.peek(Token![try])
    {
        let ident = input.call(syn::Ident::parse_any)?;
        return Ok(syn::PathSegment::from(ident));
    }

    let ident = if let Ok(x) = input.parse::<Token![_]>() {
        syn::Ident::new("_", x.span)
    } else if input.peek(Token![Self]) {
        input.call(syn::Ident::parse_any)?
    } else {
        input.parse()?
    };

    if input.peek(Token![<])
        && !input.peek(Token![<=])
        && !input.peek(Token![<<=])
        // || input.peek(Token![::]) && input.peek3(Token![<]) // removed
    {
        Ok(syn::PathSegment {
            ident,
            arguments: syn::PathArguments::AngleBracketed(input.parse()?),
        })
    } else {
        Ok(syn::PathSegment::from(ident))
    }
}

impl From<syn::PathSegment> for PathSegment {
    fn from(value: syn::PathSegment) -> Self {
        Self::Typical(value)
    }
}

impl From<syn::Path> for Path {
    fn from(
        syn::Path {
            leading_colon,
            segments,
        }: syn::Path,
    ) -> Self {
        Self {
            leading_colon,
            segments: segments.into_iter().map(PathSegment::from).collect(),
        }
    }
}

pub trait PathExt {
    #[must_use]
    fn starts_with(&self, prefix: &Self) -> bool;

    #[must_use]
    fn strip_prefix(self, prefix: &Self) -> Self;

    #[must_use]
    fn ends_with(&self, suffix: &Self) -> bool;

    #[must_use]
    fn parent(self) -> Option<Self>
    where
        Self: Sized;

    #[must_use]
    fn is_empty(&self) -> bool;

    #[must_use]
    fn concat(self, other: Self) -> Self;
}

macro_rules! impl_path_ext {
    ($ty:ty) => {
        impl PathExt for $ty {
            fn starts_with(&self, prefix: &Self) -> bool {
                self.segments.len() >= prefix.segments.len()
                    && self
                        .segments
                        .iter()
                        .zip(prefix.segments.iter())
                        .all(|(a, b)| a == b)
            }

            fn strip_prefix(self, prefix: &Self) -> Self {
                if !self.starts_with(prefix) {
                    return self;
                }

                Self {
                    leading_colon: self.leading_colon.clone(),
                    segments: self
                        .segments
                        .into_iter()
                        .skip(prefix.segments.len())
                        .collect::<Punctuated<_, _>>(),
                }
            }

            fn ends_with(&self, suffix: &Self) -> bool {
                self.segments.len() >= suffix.segments.len()
                    && self
                        .segments
                        .iter()
                        .rev()
                        .zip(suffix.segments.iter().rev())
                        .all(|(a, b)| a == b)
            }

            fn parent(mut self) -> Option<Self>
            where
                Self: Sized,
            {
                self.segments.pop().map(|_| self)
            }

            fn is_empty(&self) -> bool {
                self.segments.is_empty()
            }

            fn concat(mut self, other: Self) -> Self {
                self.segments.extend(other.segments);
                self
            }
        }
    };
}

impl_path_ext!(Path);
impl_path_ext!(syn::Path);

impl<'de> Deserialize<'de> for PathWithOrdinal {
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
                ordinal: usize,
            },
            Inline(#[serde(deserialize_with = "crate::serde::deserialize_one_syn")] crate::Path),
        }

        impl From<Either> for PathWithOrdinal {
            fn from(value: Either) -> Self {
                match value {
                    Either::Expanded { path, ordinal } => Self { path, ordinal },
                    Either::Inline(path) => Self { path, ordinal: 0 },
                }
            }
        }

        Ok(Either::deserialize(deserializer)?.into())
    }
}

impl Display for PathWithOrdinal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (#{})", self.path.to_token_stream(), self.ordinal)
    }
}
