mod iter_items;
mod iter_stmts;

pub use iter_stmts::*;

use derive_more::From;
use syn::ExprAsync;
use syn::ExprClosure;
use syn::File;
use syn::ImplItem;
use syn::Item;
use syn::Stmt;
use syn::TraitItem;
use syn::TraitItemFn;
use syn::Type;
use syn::TypePath;
use syn::spanned::Spanned;
use syn::token::Brace;

use crate::err::TryInsertItemError;
use crate::syn::MatchesExt;
use crate::syn::PathSegmentInner;
use crate::syn::TypePathSegment;
use crate::syn::into_block_expr;

/// Refers to any item.
#[derive(Debug, Clone)]
pub enum AnyItem {
    File(File),
    Item(Item),
    Trait(TraitItem),
    Impl(ImplItem),
    Closure(ExprClosure),
    Async(ExprAsync),
    // Struct field
    // Enum variant
    // Union field
    // Foreign(ForeignItem),
}

/// Immutable reference to any item.
#[derive(Debug, Copy, Clone)]
pub enum AnyItemRef<'a> {
    File(&'a File),
    Item(&'a Item),
    Trait(&'a TraitItem),
    Impl(&'a ImplItem),
    Closure(&'a ExprClosure),
    Async(&'a ExprAsync),
    // Foreign(&'a ForeignItem),
}

/// Mutable reference to any item.
#[derive(Debug, From)]
pub enum AnyItemMut<'a> {
    File(&'a mut File),
    Item(&'a mut Item),
    Trait(&'a mut TraitItem),
    Impl(&'a mut ImplItem),
    Closure(&'a mut ExprClosure),
    Async(&'a mut ExprAsync),
}

impl AnyItem {
    #[must_use]
    pub(crate) fn as_ref(&self) -> AnyItemRef<'_> {
        match self {
            Self::File(file) => AnyItemRef::File(file),
            Self::Item(item) => AnyItemRef::Item(item),
            Self::Trait(trait_item) => AnyItemRef::Trait(trait_item),
            Self::Impl(impl_item) => AnyItemRef::Impl(impl_item),
            Self::Closure(closure) => AnyItemRef::Closure(closure),
            Self::Async(expr_async) => AnyItemRef::Async(expr_async),
        }
    }
}

impl AnyItemRef<'_> {
    /// Note: Multiple items can match a segment
    #[rustfmt::skip]
    pub(crate) fn matches_segment(&self, segment: &PathSegmentInner) -> bool {
        use PathSegmentInner as S;
        use syn::PathArguments as A;
        use syn::PathSegment as sS;

        match self {
            Self::Item(Item::Const(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            Self::Item(Item::Enum(x)) => match segment {
                S::Type(_) => false, // give warning to not use type variant here
                S::Typical(sS { ident, arguments: A::None }) => ident.matches(&x.ident),
                S::Typical(sS { ident: _, arguments: A::Parenthesized(_) }) => false,
                S::Typical(sS { ident, arguments: A::AngleBracketed(angle) }) => ident.matches(&x.ident) && angle.args.matches(&x.generics.params),
                S::Closure(_) => false,
                S::Async(_) => false,
            },
            Self::Item(Item::ExternCrate(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            Self::Item(Item::Mod(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            Self::Item(Item::Static(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            Self::Item(Item::Struct(x)) => match segment {
                S::Type(_) => false, // give warning to not use type variant here
                S::Typical(sS { ident, arguments: A::None }) => ident.matches(&x.ident),
                S::Typical(sS { ident: _, arguments: A::Parenthesized(_) }) => false,
                S::Typical(sS { ident, arguments: A::AngleBracketed(angle) }) => ident.matches(&x.ident) && angle.args.matches(&x.generics.params),
                S::Closure(_) => false,
                S::Async(_) => false,
            },
            Self::Item(Item::Trait(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            Self::Item(Item::Fn(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.sig.ident),
            Self::Item(Item::ForeignMod(_)) => false, // *barely* not necessary. no need for a target cause no body, and #[accessible] works in other ways :)
            Self::Item(Item::Impl(x)) => match (x.trait_.as_ref(), segment) {
                (Some((item_trait, _)), S::Type(TypePathSegment { type_: path_type, trait_: Some(path_trait), .. })) => path_trait.matches(item_trait) && path_type.matches(&x.self_ty),
                (None, S::Typical(struct_)) => {
                    Type::Path(TypePath { attrs: vec![], qself: None, path: syn::Path { leading_colon: None, segments: core::iter::once(struct_.clone()).collect(), }, }).matches(&*x.self_ty)
                },
                (None, S::Type(TypePathSegment { type_, as_token: None, .. })) => type_.matches(&x.self_ty),
                _ => false,
            },
            Self::Item(Item::Macro(_)) => false, // ? consider
            Self::Item(Item::TraitAlias(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => x.ident.matches(ident),
            Self::Item(Item::Type(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => x.ident.matches(ident),
            Self::Item(Item::Union(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => x.ident.matches(ident),
            Self::Item(Item::Use(_)) => false, // yeah no use path resolution, intentional choice.
            Self::Item(_) => false,
            Self::File(_) => false,
            Self::Impl(ImplItem::Const(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            Self::Impl(ImplItem::Fn(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.sig.ident),
            Self::Impl(ImplItem::Macro(_)) => false,
            Self::Impl(ImplItem::Type(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            Self::Impl(ImplItem::Verbatim(_)) => false,
            Self::Impl(_) => false,
            Self::Trait(TraitItem::Const(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            Self::Trait(TraitItem::Fn(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.sig.ident),
            Self::Trait(TraitItem::Macro(_)) => false,
            Self::Trait(TraitItem::Type(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            Self::Trait(TraitItem::Verbatim(_)) => false,
            Self::Trait(_) => false,
            Self::Closure(_) => matches!(segment, S::Closure(_)),
            Self::Async(_) => matches!(segment, S::Async(_)),
        }
    }

    #[must_use]
    pub(crate) const fn name(&self) -> &'static str {
        match self {
            Self::File(_) => "file",
            Self::Item(_) => "item",
            Self::Trait(_) => "trait",
            Self::Impl(_) => "impl",
            Self::Closure(_) => "closure",
            Self::Async(_) => "async",
        }
    }
}

impl<'a> AnyItemMut<'a> {
    #[must_use]
    pub(crate) fn as_ref(&self) -> AnyItemRef<'_> {
        match self {
            Self::File(x) => AnyItemRef::File(x),
            Self::Item(x) => AnyItemRef::Item(x),
            Self::Trait(x) => AnyItemRef::Trait(x),
            Self::Impl(x) => AnyItemRef::Impl(x),
            Self::Closure(x) => AnyItemRef::Closure(x),
            Self::Async(x) => AnyItemRef::Async(x),
        }
    }

    #[must_use]
    pub(crate) fn into_ref(self) -> AnyItemRef<'a> {
        match self {
            Self::File(x) => AnyItemRef::File(x),
            Self::Item(x) => AnyItemRef::Item(x),
            Self::Trait(x) => AnyItemRef::Trait(x),
            Self::Impl(x) => AnyItemRef::Impl(x),
            Self::Closure(x) => AnyItemRef::Closure(x),
            Self::Async(x) => AnyItemRef::Async(x),
        }
    }

    #[rustfmt::skip]
    pub fn try_insert_item(&mut self, item: AnyItem) -> Result<(), TryInsertItemError> {
        match (self, item) {
            (AnyItemMut::File(file), AnyItem::Item(item)) => file.items.push(item),
            (AnyItemMut::File(_), item) => return Err(TryInsertItemError::Failed { found: item.as_ref().name(), expected: "item" }),

            (AnyItemMut::Item(Item::Mod(module)), AnyItem::Item(item)) => { module.content.get_or_insert_with(|| (Brace(item.span()), vec![item])); },
            (AnyItemMut::Item(Item::Mod(_)), item) => return Err(TryInsertItemError::Failed { found: item.as_ref().name(), expected: "item" }),

            (AnyItemMut::Item(Item::Fn(item_fn)), AnyItem::Item(item)) => { item_fn.block.stmts.insert(0, Stmt::Item(item)) },
            (AnyItemMut::Item(Item::Fn(_)), item) => return Err(TryInsertItemError::Failed { found: item.as_ref().name(), expected: "item" }),

            (AnyItemMut::Item(Item::Trait(trait_item)), AnyItem::Trait(item)) => trait_item.items.push(item),
            (AnyItemMut::Item(Item::Trait(_)), item) => return Err(TryInsertItemError::Failed { found: item.as_ref().name(), expected: "trait item" }),

            (AnyItemMut::Item(Item::Impl(impl_item)), AnyItem::Impl(item)) => impl_item.items.push(item),
            (AnyItemMut::Item(Item::Impl(_)), item) => return Err(TryInsertItemError::Failed { found: item.as_ref().name(), expected: "impl item" }),

            (AnyItemMut::Item(_), _) => return Err(TryInsertItemError::Failed { found: "unknown regular item", expected: "impl item" }),

            (AnyItemMut::Trait(TraitItem::Fn(TraitItemFn { default: Some(block), .. })), AnyItem::Item(item)) => { block.stmts.insert(0, Stmt::Item(item)) },
            (AnyItemMut::Trait(TraitItem::Fn(TraitItemFn { default: None, .. })), AnyItem::Item(_)) => return Err(TryInsertItemError::Failed { found: "trait item fn with no body", expected: "trait item fn with body" }),
            (AnyItemMut::Trait(_), _) => return Err(TryInsertItemError::Failed { found: "non-fn item", expected: "trait fn item" }),

            (AnyItemMut::Impl(ImplItem::Fn(item_fn)), AnyItem::Item(item)) => item_fn.block.stmts.insert(0, Stmt::Item(item)),
            (AnyItemMut::Impl(ImplItem::Fn(_)), item) => return Err(TryInsertItemError::Failed { found: item.as_ref().name(), expected: "item" }),
            (AnyItemMut::Impl(_), _) => return Err(TryInsertItemError::Failed { found: "non-fn item", expected: "impl fn item" }),

            (AnyItemMut::Closure(ExprClosure { body, .. }), AnyItem::Item(item)) => into_block_expr(body).block.stmts.insert(0, Stmt::Item(item)),
            (AnyItemMut::Closure(_), item) => return Err(TryInsertItemError::Failed { expected: "item", found: item.as_ref().name() }),

            (AnyItemMut::Async(block), AnyItem::Item(item)) => { block.block.stmts.insert(0, Stmt::Item(item)) },
            (AnyItemMut::Async(_), item) => return Err(TryInsertItemError::Failed { found: item.as_ref().name(), expected: "item" }),
        }
        Ok(())
    }
}
