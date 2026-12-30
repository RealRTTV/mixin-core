use core::iter::empty;

use derive_more::From;
use syn::Expr;
use syn::File;
use syn::FnArg;
use syn::GenericParam;
use syn::ImplItem;
use syn::ImplItemConst;
use syn::ImplItemFn;
use syn::ImplItemMacro;
use syn::ImplItemType;
use syn::Item;
use syn::ItemConst;
use syn::ItemFn;
use syn::ItemMacro;
use syn::ItemMod;
use syn::ItemType;
use syn::Local;
use syn::Pat;
use syn::ReturnType;
use syn::Signature;
use syn::Stmt;
use syn::TraitItem;
use syn::TraitItemConst;
use syn::TraitItemFn;
use syn::TraitItemMacro;
use syn::TraitItemType;
use syn::Type;
use syn::TypeParamBound;
use syn::TypePath;
use syn::WhereClause;
use syn::WherePredicate;
use syn::spanned::Spanned;
use syn::token::Brace;

use crate::MatchesExt;
use crate::PathSegmentInner;
use crate::TypePathSegment;
use crate::err::TryInsertItemError;

/// Refers to any item.
#[derive(Debug, Clone)]
pub enum AnyItem {
    File(File),
    Item(Item),
    Trait(TraitItem),
    Impl(ImplItem),
    // Foreign(ForeignItem),
}

/// Immutable reference to any item.
#[derive(Debug, Copy, Clone)]
pub enum AnyItemRef<'a> {
    File(&'a File),
    Item(&'a Item),
    Trait(&'a TraitItem),
    Impl(&'a ImplItem),
    // Foreign(&'a ForeignItem),
}

/// Mutable reference to any item.
#[derive(Debug, From)]
pub enum AnyItemMut<'a> {
    File(&'a mut File),
    Item(&'a mut Item),
    Trait(&'a mut TraitItem),
    Impl(&'a mut ImplItem),
}

impl AnyItem {
    #[must_use]
    pub fn as_ref(&self) -> AnyItemRef<'_> {
        match self {
            AnyItem::File(file) => AnyItemRef::File(file),
            AnyItem::Item(item) => AnyItemRef::Item(item),
            AnyItem::Trait(trait_item) => AnyItemRef::Trait(trait_item),
            AnyItem::Impl(impl_item) => AnyItemRef::Impl(impl_item),
        }
    }

    #[rustfmt::skip]
    pub fn try_into_item(self) -> Option<Item> {
        match self {
            AnyItem::File(_) => None,
            AnyItem::Item(item) => Some(item),
            AnyItem::Trait(TraitItem::Const(TraitItemConst { attrs, modifiers, const_token, ident, generics, colon_token, ty, default: Some((eq_token, expr)), semi_token  })) => Some(Item::Const(ItemConst { attrs, modifiers, const_token, ident, generics, colon_token, ty: Box::new(ty), semi_token, eq_token, expr: Box::new(expr), vis: syn::Visibility::Inherited })),
            AnyItem::Trait(TraitItem::Fn(TraitItemFn { attrs, modifiers, sig, default: Some(block), semi_token: _ })) => Some(Item::Fn(ItemFn { attrs, modifiers, sig, block: Box::new(block), vis: syn::Visibility::Inherited })),
            AnyItem::Trait(TraitItem::Macro(TraitItemMacro { attrs, mac, semi_token })) => Some(Item::Macro(ItemMacro { attrs, mac, semi_token, ident: None })),
            AnyItem::Trait(TraitItem::Type(TraitItemType { attrs, modifiers, type_token, ident, generics, colon_token: _, bounds: _, default: Some((eq_token, ty)), semi_token  })) => Some(Item::Type(ItemType { attrs, vis: syn::Visibility::Inherited, modifiers, type_token, ident, generics, eq_token, ty: Box::new(ty), semi_token, where_clause_placement: syn::WhereClausePlacement::Early  })),
            AnyItem::Trait(TraitItem::Verbatim(tokens)) => Some(Item::Verbatim(tokens)),
            AnyItem::Impl(ImplItem::Const(ImplItemConst { attrs, vis, modifiers, const_token, ident, generics, colon_token, ty, eq_token, expr, semi_token })) => Some(Item::Const(ItemConst { attrs, vis, modifiers, const_token, ident, generics, colon_token, ty: Box::new(ty), eq_token, expr: Box::new(expr), semi_token  })),
            AnyItem::Impl(ImplItem::Fn(ImplItemFn { attrs, vis, modifiers, sig, block  })) => Some(Item::Fn(ItemFn { attrs, vis, modifiers, sig, block: Box::new(block) })),
            AnyItem::Impl(ImplItem::Macro(ImplItemMacro { attrs, mac, semi_token  })) => Some(Item::Macro(ItemMacro { attrs, ident: None, mac, semi_token })),
            AnyItem::Impl(ImplItem::Type(ImplItemType { attrs, vis, modifiers, type_token, ident, generics, eq_token, ty, semi_token  })) => Some(Item::Type(ItemType { attrs, vis, modifiers, type_token, ident, generics, eq_token, ty: Box::new(ty), semi_token, where_clause_placement: syn::WhereClausePlacement::Early })),
            AnyItem::Impl(ImplItem::Verbatim(tokens)) => Some(Item::Verbatim(tokens)),
            _ => None,
        }
    }
}

impl<'a> AnyItemRef<'a> {
    /// Note: Multiple items can match a segment
    #[rustfmt::skip]
    pub fn matches_segment(&self, segment: &PathSegmentInner) -> bool {
        use AnyItemRef as AI;
        use PathSegmentInner as S;
        use syn::PathArguments as A;
        use syn::PathSegment as sS;

        match self {
            AI::Item(Item::Const(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            AI::Item(Item::Enum(x)) => match segment {
                S::Type(_) => false, // give warning to not use type variant here
                S::Typical(sS { ident, arguments: A::None }) => ident.matches(&x.ident),
                S::Typical(sS { ident: _, arguments: A::Parenthesized(_) }) => false,
                S::Typical(sS { ident, arguments: A::AngleBracketed(angle) }) => ident.matches(&x.ident) && angle.args.matches(&x.generics.params),
            },
            AI::Item(Item::ExternCrate(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            AI::Item(Item::Mod(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            AI::Item(Item::Static(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            AI::Item(Item::Struct(x)) => match segment {
                S::Type(_) => false, // give warning to not use type variant here
                S::Typical(sS { ident, arguments: A::None }) => ident.matches(&x.ident),
                S::Typical(sS { ident: _, arguments: A::Parenthesized(_) }) => false,
                S::Typical(sS { ident, arguments: A::AngleBracketed(angle) }) => ident.matches(&x.ident) && angle.args.matches(&x.generics.params),
            },
            AI::Item(Item::Trait(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            AI::Item(Item::Fn(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.sig.ident),
            AI::Item(Item::ForeignMod(_)) => false, // *barely* not necessary. no need for a target cause no body, and #[accessible] works in other ways :)
            AI::Item(Item::Impl(x)) => match (x.trait_.as_ref(), segment) {
                (Some((item_trait, _)), S::Type(TypePathSegment { type_: path_type, trait_: Some(path_trait), .. })) => path_trait.matches(item_trait) && path_type.matches(&x.self_ty),
                (None, S::Typical(struct_)) => {
                    dbg!(Type::Path(TypePath { attrs: vec![], qself: None, path: syn::Path { leading_colon: None, segments: std::iter::once(struct_.clone()).collect(), }, }).matches(&*x.self_ty))
                },
                (None, S::Type(TypePathSegment { type_, as_token: None, .. })) => type_.matches(&x.self_ty),
                _ => false,
            },
            AI::Item(Item::Macro(_)) => false, // ? consider
            AI::Item(Item::TraitAlias(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => x.ident.matches(ident),
            AI::Item(Item::Type(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => x.ident.matches(ident),
            AI::Item(Item::Union(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => x.ident.matches(ident),
            AI::Item(Item::Use(_)) => false, // yeah no use path resolution, intentional choice.
            AI::Item(_) => false,
            AI::File(_) => false,
            AI::Impl(ImplItem::Const(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            AI::Impl(ImplItem::Fn(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.sig.ident),
            AI::Impl(ImplItem::Macro(_)) => false,
            AI::Impl(ImplItem::Type(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            AI::Impl(ImplItem::Verbatim(_)) => false,
            AI::Impl(_) => false,
            AI::Trait(TraitItem::Const(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            AI::Trait(TraitItem::Fn(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.sig.ident),
            AI::Trait(TraitItem::Macro(_)) => false,
            AI::Trait(TraitItem::Type(x)) if let S::Typical(sS { ident, arguments: A::None }) = segment => ident.matches(&x.ident),
            AI::Trait(TraitItem::Verbatim(_)) => false,
            AI::Trait(_) => false,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            AnyItemRef::File(_) => "file",
            AnyItemRef::Item(_) => "item",
            AnyItemRef::Trait(_) => "trait",
            AnyItemRef::Impl(_) => "impl",
        }
    }
}

impl<'a> AnyItemMut<'a> {
    #[must_use]
    pub fn as_ref(&self) -> AnyItemRef<'_> {
        match self {
            Self::File(x) => AnyItemRef::File(x),
            Self::Item(x) => AnyItemRef::Item(x),
            Self::Trait(x) => AnyItemRef::Trait(x),
            Self::Impl(x) => AnyItemRef::Impl(x),
        }
    }

    #[must_use]
    pub fn iter_children_mut(self) -> Box<dyn Iterator<Item = AnyItemMut<'a>> + 'a> {
        type Iter<'a> = Box<dyn Iterator<Item = AnyItemMut<'a>> + 'a>;

        fn iter_block<'a>(stmts: std::slice::IterMut<'a, Stmt>) -> Iter<'a> {
            Box::new(stmts.flat_map(|stmt| match stmt {
                Stmt::Local(Local {
                    init: Some(init), ..
                }) => iter_expr(init.expr.as_mut()),
                Stmt::Item(item) => Box::new(core::iter::once(AnyItemMut::Item(item))),
                Stmt::Expr(expr, _) => iter_expr(expr),
                _ => Box::new(empty()),
            }))
        }

        fn iter_expr<'a>(expr: &'a mut Expr) -> Iter<'a> {
            match expr {
                Expr::Array(e) => Box::new(e.elems.iter_mut().flat_map(iter_expr)),
                Expr::Assign(e) => Box::new(
                    vec![&mut *e.left, &mut *e.right]
                        .into_iter()
                        .flat_map(iter_expr),
                ),
                Expr::Async(e) => iter_block(e.block.stmts.iter_mut()),
                Expr::Await(e) => Box::new(iter_expr(&mut *e.base)),
                Expr::Binary(e) => Box::new(
                    vec![&mut *e.left, &mut *e.right]
                        .into_iter()
                        .flat_map(iter_expr),
                ),
                Expr::Block(e) => iter_block(e.block.stmts.iter_mut()),
                Expr::Break(e) => Box::new(e.expr.as_deref_mut().into_iter().flat_map(iter_expr)),
                Expr::Call(e) => {
                    Box::new(iter_expr(&mut *e.func).chain(e.args.iter_mut().flat_map(iter_expr)))
                }
                Expr::Cast(e) => iter_expr(&mut *e.expr),
                Expr::Closure(e) => Box::new(e.inputs.iter_mut().flat_map(iter_pat).chain(iter_expr(&mut *e.body))),
                Expr::Const(e) => iter_block(e.block.stmts.iter_mut()),
                Expr::Continue(_) => Box::new(empty()),
                Expr::Field(e) => iter_expr(&mut *e.base),
                Expr::ForLoop(e) => {
                    Box::new(iter_pat(&mut e.pat).chain(iter_expr(&mut *e.expr)).chain(iter_block(e.body.stmts.iter_mut())))
                }
                Expr::Group(e) => iter_expr(&mut *e.expr),
                Expr::If(e) => Box::new(
                    iter_expr(&mut *e.cond)
                        .chain(iter_block(e.then_branch.stmts.iter_mut()))
                        .chain(e.else_branch.iter_mut().flat_map(|(_, x)| iter_expr(x))),
                ),
                Expr::Index(e) => Box::new(
                    vec![&mut *e.expr, &mut *e.index]
                        .into_iter()
                        .flat_map(iter_expr),
                ),
                Expr::Infer(_) => Box::new(empty()),
                Expr::Let(e) => Box::new(iter_pat(&mut e.pat).chain(iter_expr(&mut *e.expr))),
                Expr::Lit(_) => Box::new(empty()),
                Expr::Loop(e) => iter_block(e.body.stmts.iter_mut()),
                Expr::Macro(_) => Box::new(empty()),
                Expr::Match(e) => Box::new(
                    iter_expr(&mut e.expr)
                        .chain(e.arms.iter_mut().flat_map(|arm| iter_pat(&mut arm.pat).chain(iter_expr(&mut *arm.body)))),
                ),
                Expr::MethodCall(e) => Box::new(
                    iter_expr(&mut *e.receiver)
                        .chain(
                            e.turbofish
                                .iter_mut()
                                .flat_map(|x| x.args.iter_mut().flat_map(iter_generic_argument)),
                        )
                        .chain(e.args.iter_mut().flat_map(iter_expr)),
                ),
                Expr::Paren(e) => iter_expr(&mut *e.expr),
                Expr::Path(e) => Box::new(
                    e.qself
                        .iter_mut()
                        .flat_map(|qself| iter_type(&mut qself.ty))
                        .chain(e.path.segments.iter_mut().flat_map(iter_path_segment)),
                ),
                Expr::Range(e) => Box::new(
                    e.start
                        .as_deref_mut()
                        .into_iter()
                        .flat_map(iter_expr)
                        .chain(e.end.as_deref_mut().into_iter().flat_map(iter_expr)),
                ),
                Expr::RawAddr(e) => iter_expr(&mut *e.expr),
                Expr::Reference(e) => iter_expr(&mut *e.expr),
                Expr::Repeat(e) => Box::new(iter_expr(&mut *e.expr).chain(iter_expr(&mut *e.len))),
                Expr::Return(e) => Box::new(e.expr.as_deref_mut().into_iter().flat_map(iter_expr)),
                Expr::Struct(e) => Box::new(
                    e.qself.iter_mut().flat_map(|q| iter_type(&mut q.ty))
                        .chain(e.path.segments.iter_mut().flat_map(iter_path_segment))
                        .chain(e.fields
                        .iter_mut()
                        .flat_map(|e| iter_expr(&mut e.expr)))
                        .chain(e.rest.as_deref_mut().into_iter().flat_map(iter_expr)),
                ),
                Expr::Try(e) => iter_expr(&mut *e.expr),
                Expr::TryBlock(e) => iter_block(e.block.stmts.iter_mut()),
                Expr::Tuple(e) => Box::new(e.elems.iter_mut().flat_map(iter_expr)),
                Expr::Unary(e) => iter_expr(&mut *e.expr),
                Expr::Unsafe(e) => iter_block(e.block.stmts.iter_mut()),
                Expr::Verbatim(_) => Box::new(empty()),
                Expr::While(e) => {
                    Box::new(iter_expr(&mut *e.cond).chain(iter_block(e.body.stmts.iter_mut())))
                }
                Expr::Yield(e) => Box::new(e.expr.as_deref_mut().into_iter().flat_map(iter_expr)),
                _ => Box::new(empty()),
            }
        }

        fn iter_pat<'a>(pat: &'a mut Pat) -> Iter<'a> {
            match pat {
                Pat::Const(p) => iter_block(p.block.stmts.iter_mut()),
                Pat::Guard(p) => Box::new(iter_pat(&mut p.pat).chain(iter_expr(&mut p.guard))),
                Pat::Ident(p) => Box::new(p.subpat.iter_mut().flat_map(|x| iter_pat(&mut x.1))),
                Pat::Lit(_) => Box::new(empty()),
                Pat::Macro(_) => Box::new(empty()),
                Pat::Or(p) => Box::new(p.cases.iter_mut().flat_map(iter_pat)),
                Pat::Paren(p) => iter_pat(&mut p.pat),
                Pat::Path(p) => Box::new(p.qself.iter_mut().flat_map(|q| iter_type(&mut q.ty)).chain(p.path.segments.iter_mut().flat_map(iter_path_segment))),
                Pat::Range(p) => Box::new(p.start.iter_mut().flat_map(|e| iter_expr(&mut *e)).chain(p.end.iter_mut().flat_map(|e| iter_expr(&mut *e)))),
                Pat::Reference(p) => iter_pat(&mut p.pat),
                Pat::Rest(_) => Box::new(empty()),
                Pat::Slice(p) => Box::new(p.elems.iter_mut().flat_map(iter_pat)),
                Pat::Struct(p) => Box::new(p.qself.iter_mut().flat_map(|q| iter_type(&mut q.ty)).chain(p.path.segments.iter_mut().flat_map(iter_path_segment)).chain(p.fields.iter_mut().flat_map(|f| iter_pat(&mut f.pat)))),
                Pat::Tuple(p) => Box::new(p.elems.iter_mut().flat_map(iter_pat)),
                Pat::TupleStruct(p) => Box::new(p.qself.iter_mut().flat_map(|q| iter_type(&mut q.ty)).chain(p.path.segments.iter_mut().flat_map(iter_path_segment)).chain(p.elems.iter_mut().flat_map(iter_pat))),
                Pat::Type(p) => Box::new(iter_pat(&mut p.pat).chain(iter_type(&mut p.ty))),
                Pat::Verbatim(_) => Box::new(empty()),
                Pat::Wild(_) => Box::new(empty()),
                _ => Box::new(empty()),
            }
        }

        fn iter_generic_param<'a>(generic: &'a mut GenericParam) -> Iter<'a> {
            match generic {
                GenericParam::Lifetime(_) => Box::new(empty()),
                GenericParam::Type(t) => {
                    let base = t.bounds.iter_mut().flat_map(iter_type_param_bound);
                    match &mut t.default {
                        Some((_, t)) => Box::new(base.chain(iter_type(t))),
                        None => Box::new(base),
                    }
                }
                GenericParam::Const(c) => {
                    let base = iter_type(&mut c.ty);
                    match &mut c.default {
                        Some((_, e)) => Box::new(base.chain(iter_expr(e))),
                        None => base,
                    }
                }
            }
        }

        fn iter_return_type<'a>(return_type: &'a mut ReturnType) -> Iter<'a> {
            match return_type {
                ReturnType::Default => Box::new(empty()),
                ReturnType::Type(_, ty) => iter_type(ty),
            }
        }

        fn iter_path_segment<'a>(segment: &'a mut syn::PathSegment) -> Iter<'a> {
            match &mut segment.arguments {
                syn::PathArguments::Parenthesized(paren) => Box::new(
                    paren
                        .inputs
                        .iter_mut()
                        .flat_map(|a| iter_type(&mut a.ty))
                        .chain(iter_return_type(&mut paren.output)),
                ),
                syn::PathArguments::AngleBracketed(angle) => {
                    Box::new(angle.args.iter_mut().flat_map(iter_generic_argument))
                }
                syn::PathArguments::None => Box::new(empty()),
            }
        }

        fn iter_generic_argument<'a>(arg: &'a mut syn::GenericArgument) -> Iter<'a> {
            match arg {
                syn::GenericArgument::Lifetime(_) => Box::new(empty()),
                syn::GenericArgument::Type(ty) => iter_type(ty),
                syn::GenericArgument::Const(expr) => iter_expr(expr),
                syn::GenericArgument::AssocType(assoc) => Box::new(
                    assoc
                        .generics
                        .iter_mut()
                        .flat_map(|x| x.args.iter_mut().flat_map(iter_generic_argument))
                        .chain(iter_type(&mut assoc.ty)),
                ),
                syn::GenericArgument::AssocConst(assoc) => Box::new(
                    assoc
                        .generics
                        .iter_mut()
                        .flat_map(|x| x.args.iter_mut().flat_map(iter_generic_argument))
                        .chain(iter_expr(&mut assoc.value)),
                ),
                syn::GenericArgument::Constraint(constraint) => Box::new(
                    constraint
                        .generics
                        .iter_mut()
                        .flat_map(|x| x.args.iter_mut().flat_map(iter_generic_argument))
                        .chain(constraint.bounds.iter_mut().flat_map(iter_type_param_bound)),
                ),
                _ => Box::new(empty()),
            }
        }

        fn iter_type_param_bound<'a>(type_param_bound: &'a mut TypeParamBound) -> Iter<'a> {
            match type_param_bound {
                TypeParamBound::Trait(t) => Box::new(
                    t.lifetimes
                        .iter_mut()
                        .flat_map(|lt| lt.lifetimes.iter_mut().flat_map(iter_generic_param))
                        .chain(t.path.segments.iter_mut().flat_map(iter_path_segment)),
                ),
                TypeParamBound::Lifetime(_) => Box::new(empty()),
                TypeParamBound::PreciseCapture(_) => Box::new(empty()),
                TypeParamBound::Verbatim(_) => Box::new(empty()),
                _ => Box::new(empty()),
            }
        }

        fn iter_sig<'a>(sig: &'a mut Signature) -> impl Iterator<Item = AnyItemMut<'a>> {
            sig.generics
                .params
                .iter_mut()
                .flat_map(iter_generic_param)
                .chain(sig.inputs.iter_mut().flat_map(|i| {
                    if let FnArg::Typed(i) = i {
                        Some(iter_type(&mut i.ty))
                    } else {
                        None
                    }
                    .into_iter()
                    .flatten()
                }))
                .chain(iter_return_type(&mut sig.output))
                .chain(iter_where(sig.generics.where_clause.as_mut()))
        }

        fn iter_where<'a>(
            where_clause: Option<&'a mut WhereClause>,
        ) -> impl Iterator<Item = AnyItemMut<'a>> {
            where_clause.into_iter().flat_map(|x| {
                x.predicates
                    .iter_mut()
                    .flat_map::<Iter<'a>, _>(|x| match x {
                        WherePredicate::Lifetime(_) => Box::new(empty()),
                        WherePredicate::Type(t) => Box::new(
                            iter_type(&mut t.bounded_ty)
                                .chain(t.bounds.iter_mut().flat_map(iter_type_param_bound)),
                        ),
                        _ => Box::new(empty()),
                    })
            })
        }

        fn iter_type<'a>(ty: &'a mut Type) -> Iter<'a> {
            match ty {
                Type::Array(t) => Box::new(iter_type(&mut *t.elem).chain(iter_expr(&mut t.len))),
                Type::FnPtr(t) => Box::new(
                    t.lifetimes
                        .iter_mut()
                        .flat_map(|lt| lt.lifetimes.iter_mut().flat_map(iter_generic_param))
                        .chain(t.inputs.iter_mut().flat_map(|a| iter_type(&mut a.ty)))
                        .chain(iter_return_type(&mut t.output)),
                ),
                Type::Group(t) => iter_type(&mut *t.elem),
                Type::ImplTrait(t) => Box::new(t.bounds.iter_mut().flat_map(iter_type_param_bound)),
                Type::Infer(_) => Box::new(empty()),
                Type::Macro(_) => Box::new(empty()),
                Type::Never(_) => Box::new(empty()),
                Type::Paren(t) => iter_type(&mut t.elem),
                Type::Path(t) => Box::new(
                    t.qself
                        .iter_mut()
                        .flat_map(|qself| iter_type(&mut qself.ty))
                        .chain(t.path.segments.iter_mut().flat_map(iter_path_segment)),
                ),
                Type::Ptr(t) => iter_type(&mut t.elem),
                Type::Reference(t) => iter_type(&mut t.elem),
                Type::Slice(t) => iter_type(&mut t.elem),
                Type::TraitObject(t) => {
                    Box::new(t.bounds.iter_mut().flat_map(iter_type_param_bound))
                }
                Type::Tuple(t) => Box::new(t.elems.iter_mut().flat_map(iter_type)),
                Type::Verbatim(_) => Box::new(empty()),
                _ => Box::new(empty()),
            }
        }

        match self {
            Self::File(file) => Box::new(file.items.iter_mut().map(Self::Item)),
            Self::Item(Item::Const(x)) => Box::new(
                (x.generics.params.iter_mut().flat_map(iter_generic_param))
                    .chain(iter_type(&mut x.ty))
                    .chain(iter_expr(&mut x.expr))
                    .chain(iter_where(x.generics.where_clause.as_mut())),
            ),
            Self::Item(Item::Static(x)) => {
                Box::new(iter_type(&mut x.ty).chain(iter_expr(&mut x.expr)))
            }
            // Self::Item(Item::Enum(x)) => Box::new(x.variants.iter_mut().map(AnyItem::EnumVariant)), // todo: add EnumVariant variant
            // Self::Item(Item::Struct(x)) => Box::new(x.fields), // todo: lots of work, need to make AnyItem::NamedField and AnyItem::UnnamedField
            // Self::Item(Item::Union(x)) => Box::new(x.fields), // todo: lots of work, need to make AnyItem::NamedField and AnyItem::UnnamedField
            Self::Item(Item::Fn(x)) => {
                Box::new(iter_sig(&mut x.sig).chain(iter_block(x.block.stmts.iter_mut())))
            }
            Self::Item(Item::Trait(x)) => Box::new(
                (x.generics.params.iter_mut().flat_map(iter_generic_param))
                    .chain(x.supertraits.iter_mut().flat_map(iter_type_param_bound))
                    .chain(iter_where(x.generics.where_clause.as_mut()))
                    .chain(x.items.iter_mut().map(Self::Trait)),
            ),
            Self::Item(Item::Impl(x)) => Box::new(
                (x.generics.params.iter_mut().flat_map(iter_generic_param))
                    .chain(x.trait_.iter_mut().flat_map(|(trait_, _)| {
                        trait_.segments.iter_mut().flat_map(iter_path_segment)
                    }))
                    .chain(iter_type(&mut x.self_ty))
                    .chain(iter_where(x.generics.where_clause.as_mut()))
                    .chain(x.items.iter_mut().map(Self::Impl)),
            ),
            Self::Item(Item::Mod(ItemMod {
                content: Some((_, items)),
                ..
            })) => Box::new(items.into_iter().map(Self::Item)),
            Self::Trait(TraitItem::Fn(TraitItemFn {
                default: Some(block),
                sig,
                ..
            })) => Box::new(iter_sig(sig).chain(iter_block(block.stmts.iter_mut()))),
            Self::Impl(ImplItem::Fn(x)) => {
                Box::new(iter_sig(&mut x.sig).chain(iter_block(x.block.stmts.iter_mut())))
            }
            _ => Box::new(empty()),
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

            (AnyItemMut::Item(_), _) => return Err(TryInsertItemError::Failed { found: "strange item to insert into", expected: "impl item" }),

            (AnyItemMut::Trait(TraitItem::Fn(TraitItemFn { default: Some(block), .. })), AnyItem::Item(item)) => { block.stmts.insert(0, Stmt::Item(item)) },
            (AnyItemMut::Trait(TraitItem::Fn(TraitItemFn { default: None, .. })), AnyItem::Item(_)) => return Err(TryInsertItemError::Failed { found: "trait item fn with no body", expected: "trait item fn with body" }),
            (AnyItemMut::Trait(_), _) => return Err(TryInsertItemError::Failed { found: "non-fn item", expected: "trait fn item" }),

            (AnyItemMut::Impl(ImplItem::Fn(item_fn)), AnyItem::Item(item)) => item_fn.block.stmts.insert(0, Stmt::Item(item)),
            (AnyItemMut::Impl(ImplItem::Fn(_)), item) => return Err(TryInsertItemError::Failed { found: item.as_ref().name(), expected: "item" }),
            (AnyItemMut::Impl(_), _) => return Err(TryInsertItemError::Failed { found: "non-fn item", expected: "impl fn item" }),
        }
        Ok(())
    }
}
