use derive_quote_to_tokens::ToTokens;
use derive_syn_parse::Parse;
use syn::Token;
use syn::punctuated::Punctuated;

#[derive(Debug, Clone, PartialEq, Parse, ToTokens)]
pub struct Path {
    pub leading_colon: Option<syn::Token![::]>,
    #[call(Punctuated::parse_terminated)]
    pub segments: Punctuated<PathSegment, syn::Token![::]>,
}

#[derive(Debug, Clone, PartialEq, Parse, ToTokens)]
pub enum PathSegment {
    #[peek(Token![<], name = "<Foo as Bar>")]
    Type(TypePathSegment),
    #[peek(syn::Ident, name = "Foo")]
    Typical(syn::PathSegment),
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

impl From<syn::PathSegment> for PathSegment {
    fn from(value: syn::PathSegment) -> Self {
        Self::Typical(value)
    }
}

impl From<syn::Path> for Path {
    fn from(syn::Path { leading_colon, segments }: syn::Path) -> Self {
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
    fn parent(self) -> Option<Self> where Self: Sized;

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
                        .collect::<Punctuated<_, Token![::]>>(),
                }
            }
        
            fn ends_with(&self, suffix: &Self) -> bool {
                self.segments.len() >= suffix.segments.len() && self.segments.iter().rev().zip(suffix.segments.iter().rev()).all(|(a, b)| a == b)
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
