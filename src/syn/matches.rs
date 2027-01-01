use core::num::NonZero;

use syn::AngleBracketedGenericArguments;
use syn::AssocConst;
use syn::AssocType;
use syn::BoundLifetimes;
use syn::CapturedParam;
use syn::Constraint;
use syn::Expr;
use syn::GenericArgument;
use syn::GenericParam;
use syn::Ident;
use syn::Lifetime;
use syn::LocalInit;
use syn::Macro;
use syn::NamedArg;
use syn::Path;
use syn::PathArguments;
use syn::PathSegment;
use syn::QSelf;
use syn::ReturnType;
use syn::Stmt;
use syn::Type;
use syn::TypeArray;
use syn::TypeFnPtr;
use syn::TypeImplTrait;
use syn::TypeParamBound;
use syn::TypePath;
use syn::TypePtr;
use syn::TypeReference;
use syn::TypeSlice;
use syn::TypeTraitObject;
use syn::TypeTuple;
use syn::punctuated::Punctuated;

pub trait MatchesExt<Rhs = Self> {
    /// Effectively == but _ / infer is a wildcard.
    fn matches(&self, other: &Rhs) -> bool;
}

impl MatchesExt for TypeArray {
    fn matches(&self, other: &Self) -> bool {
        self.attrs == other.attrs
            && self.bracket_token == other.bracket_token
            && self.elem.matches(&other.elem)
            && self.len.matches(&other.len)
            && self.semi_token == other.semi_token
    }
}

impl MatchesExt for TypeFnPtr {
    fn matches(&self, other: &Self) -> bool {
        self.attrs == other.attrs
            && self.lifetimes.matches(&other.lifetimes)
            && self.unsafety == other.unsafety
            && self.abi == other.abi
            && self.fn_token == other.fn_token
            && self.paren_token == other.paren_token
            && self.inputs.matches(&other.inputs)
            && self.variadic == other.variadic
            && self.output.matches(&other.output)
    }
}

impl MatchesExt for TypeImplTrait {
    fn matches(&self, other: &Self) -> bool {
        self.attrs == other.attrs
            && self.bounds == other.bounds
            && self.impl_token == other.impl_token
    }
}

impl MatchesExt for TypePath {
    fn matches(&self, other: &Self) -> bool {
        self.attrs == other.attrs
            && self.path.matches(&other.path)
            && self.qself.matches(&other.qself)
    }
}

impl MatchesExt for Path {
    fn matches(&self, other: &Self) -> bool {
        self.segments
            .iter()
            .rev()
            .zip(other.segments.iter().rev())
            .all(|(a, b)| a.matches(b))
    }
}

impl MatchesExt for PathSegment {
    fn matches(&self, other: &Self) -> bool {
        if self.ident == "_" {
            return true;
        }

        if self.ident != other.ident {
            return false;
        }

        match (&self.arguments, &other.arguments) {
            (PathArguments::None, PathArguments::None) => true,
            (PathArguments::AngleBracketed(a), PathArguments::AngleBracketed(b)) => a.matches(b),
            (PathArguments::Parenthesized(a), PathArguments::Parenthesized(b)) => {
                a.inputs.matches(&b.inputs) && a.output.matches(&b.output)
            }
            _ => false,
        }
    }
}

impl MatchesExt for QSelf {
    fn matches(&self, other: &Self) -> bool {
        self.position == other.position && self.ty.matches(&other.ty)
    }
}

impl MatchesExt for TypePtr {
    fn matches(&self, other: &Self) -> bool {
        self.attrs == other.attrs
            && self.elem.matches(&other.elem)
            && self.mutability == other.mutability
    }
}

impl MatchesExt for TypeReference {
    fn matches(&self, other: &Self) -> bool {
        self.attrs == other.attrs
            && self.lifetime.matches(&other.lifetime)
            && self.mutability == other.mutability
            && self.elem.matches(&other.elem)
    }
}

impl MatchesExt for TypeSlice {
    fn matches(&self, other: &Self) -> bool {
        self.attrs == other.attrs && self.elem.matches(&other.elem)
    }
}

impl MatchesExt for TypeTraitObject {
    fn matches(&self, other: &Self) -> bool {
        self.attrs == other.attrs && self.bounds.matches(&other.bounds)
    }
}

impl MatchesExt for TypeTuple {
    fn matches(&self, other: &Self) -> bool {
        self.attrs == other.attrs && self.elems.matches(&other.elems)
    }
}

impl MatchesExt for Type {
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Array(lhs), Self::Array(rhs)) => lhs.matches(rhs),
            (Self::FnPtr(lhs), Self::FnPtr(rhs)) => lhs.matches(rhs),
            (Self::Group(lhs), Self::Group(rhs)) => lhs.elem.matches(&rhs.elem),
            (Self::ImplTrait(lhs), Self::ImplTrait(rhs)) => lhs.matches(rhs),
            (Self::Infer(_), _) => true,
            (Self::Macro(lhs), Self::Macro(rhs)) => lhs == rhs,
            (Self::Never(lhs), Self::Never(rhs)) => lhs == rhs,
            (Self::Paren(lhs), Self::Paren(rhs)) => lhs.elem.matches(&rhs.elem),
            (Self::Path(lhs), Self::Path(rhs)) => lhs.matches(rhs),
            (Self::Ptr(lhs), Self::Ptr(rhs)) => lhs.matches(rhs),
            (Self::Reference(lhs), Self::Reference(rhs)) => lhs.matches(rhs),
            (Self::Slice(lhs), Self::Slice(rhs)) => lhs.matches(rhs),
            (Self::TraitObject(lhs), Self::TraitObject(rhs)) => lhs.matches(rhs),
            (Self::Tuple(lhs), Self::Tuple(rhs)) => lhs.matches(rhs),
            (Self::Verbatim(_), Self::Verbatim(_)) => true,
            _ => false,
        }
    }
}

impl MatchesExt for Expr {
    fn matches(&self, _other: &Self) -> bool {
        // todo: make better lol
        matches!(self, Self::Infer(_))
    }
}

impl MatchesExt for Lifetime {
    fn matches(&self, other: &Self) -> bool {
        self.ident.matches(&other.ident)
    }
}

impl MatchesExt for BoundLifetimes {
    fn matches(&self, other: &Self) -> bool {
        self.lifetimes.matches(&other.lifetimes)
    }
}

impl MatchesExt for GenericParam {
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Lifetime(a), Self::Lifetime(b)) => a.lifetime.matches(&b.lifetime),
            (Self::Type(a), Self::Type(b)) => {
                a.attrs == b.attrs && a.ident.matches(&b.ident) && a.bounds.matches(&b.bounds)
            }
            (Self::Const(a), Self::Const(b)) => {
                a.attrs == b.attrs
                    && a.ty.matches(&b.ty)
                    && a.default
                        .as_ref()
                        .zip(b.default.as_ref())
                        .is_none_or(|((_, a), (_, b))| a.matches(b))
            }
            _ => false,
        }
    }
}

impl MatchesExt for TypeParamBound {
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Trait(a), Self::Trait(b)) => {
                a.lifetimes.matches(&b.lifetimes)
                    && a.maybe == b.maybe
                    && a.path.matches(&b.path)
                    && a.modifiers == b.modifiers
            }
            (Self::Lifetime(a), Self::Lifetime(b)) => a.matches(b),
            (Self::PreciseCapture(a), Self::PreciseCapture(b)) => a.params.matches(&b.params),
            (Self::Verbatim(_), Self::Verbatim(_)) => true,
            _ => false,
        }
    }
}

impl MatchesExt for CapturedParam {
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Lifetime(a), Self::Lifetime(b)) => a.matches(b),
            (Self::Ident(a), Self::Ident(b)) => a.matches(b),
            _ => false,
        }
    }
}

impl MatchesExt for GenericArgument {
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Type(Type::Infer(_)), Self::Type(_) | Self::Const(_)) => true,
            (Self::Lifetime(a), Self::Lifetime(b)) => a.matches(b),
            (Self::Type(a), Self::Type(b)) => a.matches(b),
            (Self::Const(a), Self::Const(b)) => a.matches(b),
            (Self::AssocType(a), Self::AssocType(b)) => a.matches(b),
            (Self::AssocConst(a), Self::AssocConst(b)) => a.matches(b),
            (Self::Constraint(a), Self::Constraint(b)) => a.matches(b),
            _ => false,
        }
    }
}

impl MatchesExt for AngleBracketedGenericArguments {
    fn matches(&self, other: &Self) -> bool {
        self.args.matches(&other.args)
    }
}

impl MatchesExt for AssocType {
    fn matches(&self, other: &Self) -> bool {
        self.ident == "_"
            || (self.ident.matches(&other.ident)
                && self.generics.matches(&other.generics)
                && self.ty.matches(&other.ty))
    }
}

impl MatchesExt for AssocConst {
    fn matches(&self, other: &Self) -> bool {
        self.ident == "_" || {
            self.ident.matches(&other.ident)
                && self.generics.matches(&other.generics)
                && self.value.matches(&other.value)
        }
    }
}

impl MatchesExt for Constraint {
    fn matches(&self, other: &Self) -> bool {
        self.ident == "_"
            || (self.ident.matches(&other.ident)
                && self.bounds.matches(&other.bounds)
                && self.generics.matches(&other.generics))
    }
}

impl MatchesExt for Ident {
    fn matches(&self, other: &Self) -> bool {
        self == "_" || self == other
    }
}

impl MatchesExt for NamedArg {
    fn matches(&self, other: &Self) -> bool {
        self.attrs == other.attrs
            && self
                .name
                .as_ref()
                .zip(self.name.as_ref())
                .is_none_or(|((a, _), (b, _))| a.matches(b))
            && self.ty.matches(&other.ty)
    }
}

impl MatchesExt for ReturnType {
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Type(_, a), Self::Default) if matches!(a.as_ref(), Type::Infer(_)) => true,
            (Self::Default, Self::Default) => true,
            (Self::Type(_, a), Self::Type(_, b)) => a.matches(b),
            _ => false,
        }
    }
}

impl MatchesExt for crate::syn::Path {
    fn matches(&self, other: &Self) -> bool {
        self.segments
            .iter()
            .rev()
            .zip(other.segments.iter().rev())
            .all(|(a, b)| a.matches(b))
    }
}

impl MatchesExt for crate::syn::PathSegmentInner {
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Type(a), Self::Type(b)) => {
                a.type_.matches(&b.type_)
                    && a.trait_
                        .as_deref()
                        .zip(b.trait_.as_deref())
                        .is_none_or(|(a, b)| a.matches(b))
            }
            (Self::Typical(a), Self::Typical(b)) => a.matches(b),
            _ => false,
        }
    }
}

impl MatchesExt for crate::syn::PathSegment {
    fn matches(&self, other: &Self) -> bool {
        self.inner.matches(&other.inner) && self.ordinal.matches(&other.ordinal)
    }
}

impl<Rhs, T: MatchesExt<Rhs>> MatchesExt<Option<Rhs>> for Option<T> {
    fn matches(&self, other: &Option<Rhs>) -> bool {
        match (self, other) {
            (None, _) => true,
            (Some(a), Some(b)) => a.matches(b),
            _ => false,
        }
    }
}

impl MatchesExt<GenericParam> for GenericArgument {
    fn matches(&self, other: &GenericParam) -> bool {
        match (self, other) {
            (Self::Lifetime(a), GenericParam::Lifetime(b)) => a.matches(&b.lifetime),
            (Self::Type(Type::Path(a)), GenericParam::Type(b)) => {
                a.path.get_ident().is_some_and(|a| a.matches(&b.ident))
            } // yeah we aren't implementing a type solver here...
            (Self::Type(Type::Infer(_)), GenericParam::Const(_)) => true,
            (Self::Const(_), GenericParam::Const(_)) => true, // yeah, we aren't implementing a type solver here
            _ => false,
        }
    }
}

impl MatchesExt for NonZero<usize> {
    fn matches(&self, other: &Self) -> bool {
        self == other
    }
}

impl MatchesExt for Stmt {
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Local(a), Self::Local(b)) =>
            /* a.pat.matches(&b.pat) &&  */
            {
                a.init.matches(&b.init)
            }
            (Self::Item(_a), Self::Item(_b)) => todo!(),
            (Self::Expr(a_expr, a_semi), Self::Expr(b_expr, b_semi)) => {
                a_expr.matches(b_expr) && a_semi == b_semi
            }
            (Self::Macro(a), Self::Macro(b)) => {
                a.semi_token.is_none_or(|_| b.semi_token.is_some()) && a.mac.matches(&b.mac)
            }
            _ => false,
        }
    }
}

impl MatchesExt for Macro {
    fn matches(&self, other: &Self) -> bool {
        dbg!(self.path.matches(&other.path)) && dbg!(self.delimiter == other.delimiter) && {
            dbg!(self.tokens.to_string() == "...") || dbg!(self.tokens.to_string() == other.tokens.to_string())
        }
    }
}

impl MatchesExt for LocalInit {
    fn matches(&self, other: &Self) -> bool {
        self.expr.matches(&other.expr)
            && self
                .diverge
                .as_ref()
                .map(|(_, a)| a.as_ref())
                .matches(&other.diverge.as_ref().map(|(_, a)| a.as_ref()))
    }
}

impl<'a, Rhs, T: MatchesExt<Rhs>> MatchesExt<&'a Rhs> for &'a T {
    fn matches(&self, other: &&'a Rhs) -> bool {
        <T as MatchesExt<Rhs>>::matches(*self, *other)
    }
}

impl<Rhs, T: MatchesExt<Rhs>> MatchesExt<Vec<Rhs>> for Vec<T> {
    fn matches(&self, other: &Vec<Rhs>) -> bool {
        self.len() == other.len() && self.iter().zip(other.iter()).all(|(a, b)| a.matches(b))
    }
}

impl<Rhs, T: MatchesExt<Rhs>, P, P2> MatchesExt<Punctuated<Rhs, P2>> for Punctuated<T, P> {
    fn matches(&self, other: &Punctuated<Rhs, P2>) -> bool {
        self.len() == other.len() && self.iter().zip(other.iter()).all(|(a, b)| a.matches(b))
    }
}
