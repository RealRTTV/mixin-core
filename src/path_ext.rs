use syn::{Token, punctuated::Punctuated};

pub trait PathExt {
    #[must_use]
    fn starts_with(&self, prefix: &Self) -> bool;

    #[must_use]
    fn strip_prefix(self, prefix: &Self) -> Self;

    #[must_use]
    fn parent(self) -> Option<Self>
    where
        Self: Sized;

    /// `::` or ``.
    #[must_use]
    fn is_empty(&self) -> bool;

    #[must_use]
    fn concat(self, other: Self) -> Self;
}

impl PathExt for syn::Path {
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
