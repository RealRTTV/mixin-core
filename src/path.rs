use derive_syn_parse::Parse;
use syn::Token;
use syn::punctuated::Punctuated;

#[derive(Debug, Clone, PartialEq, Parse)]
pub struct Path {
    pub leading_colon: Option<syn::Token![::]>,
    #[call(Punctuated::parse_terminated)]
    pub segments: Punctuated<PathSegment, syn::Token![::]>,
}

#[derive(Debug, Clone, PartialEq, Parse)]
pub enum PathSegment {
    #[peek(Token![<], name = "<Foo as Bar>")]
    Impl(ImplPathSegment),
    #[peek(syn::Ident, name = "Foo")]
    Typical(syn::PathSegment),
}

#[derive(Debug, Clone, PartialEq, Parse)]
pub struct ImplPathSegment {
    pub lt: Token![<],
    pub type_: syn::PathSegment,
    pub as_token: Token![as],
    pub trait_: syn::PathSegment,
    pub gt: Token![>],
}

impl Path {
    #[must_use]
    fn starts_with(&self, prefix: &Self) -> bool {
        self.segments.len() >= prefix.segments.len()
            && self
                .segments
                .iter()
                .zip(prefix.segments.iter())
                .all(|(a, b)| a == b)
    }

    #[must_use]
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

    #[must_use]
    fn parent(mut self) -> Option<Self>
    where
        Self: Sized,
    {
        self.segments.pop().map(|_| self)
    }

    #[must_use]
    fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    #[must_use]
    fn concat(mut self, other: Self) -> Self {
        self.segments.extend(other.segments);
        self
    }
}
