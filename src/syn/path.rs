#![allow(
    clippy::used_underscore_binding,
    clippy::redundant_closure_call,
    reason = "derive_syn_parse::Parse"
)]

use core::num::NonZero;

use derive_quote_to_tokens::ToTokens;
use derive_syn_parse::Parse;
use quote::ToTokens;
use syn::LitInt;
use syn::Token;
use syn::custom_keyword;
use syn::ext::IdentExt;
use syn::parse::ParseStream;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;

use crate::err::ItemForPathWithinFileError;
use crate::syn::AnyItemMut;

#[derive(Debug, Clone, PartialEq, Eq, Parse, ToTokens)]
pub struct Path {
    pub leading_colon: Option<syn::Token![::]>,
    #[call(Punctuated::parse_terminated)]
    pub segments: Punctuated<PathSegment, syn::Token![::]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Parse)]
pub struct PathSegment {
    pub inner: PathSegmentInner,
    pub hashtag_token: Option<Token![#]>,
    #[parse_if(hashtag_token.is_some())]
    #[call(parse_nz_usize)]
    pub ordinal: Option<NonZero<usize>>,
}

custom_keyword!(closure);

#[derive(Debug, Clone, PartialEq, Eq, Parse, ToTokens)]
pub enum PathSegmentInner {
    #[peek(Token![<], name = "<Foo as Bar>")]
    Type(TypePathSegment),
    #[peek_with(|i: ParseStream| i.peek(syn::Ident) || i.peek(syn::Token![_]), name = "Foo")]
    Typical(#[call(parse_regular_path_segment)] syn::PathSegment),
    #[peek_with(|i: ParseStream| i.peek(Token![#]) && i.peek2(closure), name = "#closure")]
    Closure(ClosurePathSegment),
    #[peek_with(|i: ParseStream| i.peek(Token![#]) && i.peek2(Token![async]), name = "#async")]
    Async(AsyncPathSegment),
}

#[derive(Debug, Clone, PartialEq, Eq, Parse, ToTokens)]
pub struct TypePathSegment {
    pub lt: Token![<],
    pub type_: Box<syn::Type>,
    pub as_token: Option<Token![as]>,
    #[parse_if(as_token.is_some())]
    pub trait_: Option<Box<syn::Path>>,
    pub gt: Token![>],
}

#[derive(Debug, Clone, PartialEq, Eq, Parse, ToTokens)]
pub struct ClosurePathSegment {
    pub hashtag_token: Token![#],
    pub closure: closure,
}

#[derive(Debug, Clone, PartialEq, Eq, Parse, ToTokens)]
pub struct AsyncPathSegment {
    pub hashtag_token: Token![#],
    pub async_token: Token![async],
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

    if input.peek(Token![<]) && !input.peek(Token![<=]) && !input.peek(Token![<<=])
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

fn parse_nz_usize(input: ParseStream) -> syn::Result<NonZero<usize>> {
    let lit = input.parse::<LitInt>()?;
    if !lit.suffix().is_empty() {
        return Err(syn::Error::new(
            lit.span(),
            "Literal suffix must be empty for non-zero usize parse",
        ));
    }

    lit.base10_parse()
}

impl From<syn::PathSegment> for PathSegment {
    fn from(value: syn::PathSegment) -> Self {
        Self {
            inner: PathSegmentInner::Typical(value),
            hashtag_token: None,
            ordinal: None,
        }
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

impl ToTokens for PathSegment {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.inner.to_tokens(tokens);
        self.hashtag_token.to_tokens(tokens);
        self.ordinal
            .zip(self.hashtag_token)
            .map(|(x, pound)| LitInt::new(&x.to_string(), pound.span()))
            .to_tokens(tokens);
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

pub fn item_for_path_within_file<'a>(
    path: crate::syn::Path,
    item: impl Into<AnyItemMut<'a>>,
) -> Result<Option<AnyItemMut<'a>>, ItemForPathWithinFileError> {
    fn item_for_path_within_file0<'a>(
        path: &[PathSegment],
        item: AnyItemMut<'a>,
    ) -> Result<Option<AnyItemMut<'a>>, ItemForPathWithinFileError> {
        let Some((segment, rest)) = path.split_first() else {
            return Ok(Some(item));
        };

        let mut result = None;

        let iter = item
            .iter_children_mut()
            .filter(|item| item.as_ref().matches_segment(&segment.inner));
        let iter2: Box<dyn Iterator<Item = AnyItemMut<'_>>> = if let Some(ordinal) = segment.ordinal
        {
            Box::new(iter.skip(ordinal.get() - 1).take(1))
        } else {
            Box::new(iter)
        };

        for item in iter2 {
            if let Some(matching_item) = item_for_path_within_file0(rest, item)?
                && result.replace(matching_item).is_some()
            {
                return Err(ItemForPathWithinFileError::MultipleFound);
            }
        }

        Ok(result)
    }

    let segments: Vec<PathSegment> = path.segments.into_iter().collect::<Vec<_>>();
    item_for_path_within_file0(&segments, item.into())
}
