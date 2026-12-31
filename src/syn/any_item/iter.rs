use core::iter::empty;
use core::iter::once;

use syn::Expr;
use syn::FnArg;
use syn::GenericParam;
use syn::ImplItem;
use syn::Item;
use syn::ItemMod;
use syn::Local;
use syn::Pat;
use syn::ReturnType;
use syn::Signature;
use syn::Stmt;
use syn::TraitItem;
use syn::TraitItemFn;
use syn::Type;
use syn::TypeParamBound;
use syn::WhereClause;
use syn::WherePredicate;

use crate::syn::AnyItemMut;

type Iter<'a> = Box<dyn Iterator<Item = AnyItemMut<'a>> + 'a>;

fn iter_block(stmts: core::slice::IterMut<'_, Stmt>) -> Iter<'_> {
    Box::new(stmts.flat_map(|stmt| match stmt {
        Stmt::Local(Local {
            init: Some(init), ..
        }) => iter_expr(init.expr.as_mut()),
        Stmt::Item(item) => Box::new(core::iter::once(AnyItemMut::Item(item))),
        Stmt::Expr(expr, _) => iter_expr(expr),
        _ => Box::new(empty()),
    }))
}

fn iter_expr(expr: &mut Expr) -> Iter<'_> {
    match expr {
        Expr::Array(e) => Box::new(e.elems.iter_mut().flat_map(iter_expr)),
        Expr::Assign(e) => Box::new(
            vec![&mut *e.left, &mut *e.right]
                .into_iter()
                .flat_map(iter_expr),
        ),
        Expr::Async(e) => Box::new(once(AnyItemMut::Async(e))),
        Expr::Await(e) => Box::new(iter_expr(&mut e.base)),
        Expr::Binary(e) => Box::new(
            vec![&mut *e.left, &mut *e.right]
                .into_iter()
                .flat_map(iter_expr),
        ),
        Expr::Block(e) => iter_block(e.block.stmts.iter_mut()),
        Expr::Break(e) => Box::new(e.expr.as_deref_mut().into_iter().flat_map(iter_expr)),
        Expr::Call(e) => {
            Box::new(iter_expr(&mut e.func).chain(e.args.iter_mut().flat_map(iter_expr)))
        }
        Expr::Cast(e) => iter_expr(&mut e.expr),
        Expr::Closure(e) => Box::new(once(AnyItemMut::Closure(e))),
        Expr::Const(e) => iter_block(e.block.stmts.iter_mut()),
        Expr::Continue(_) => Box::new(empty()),
        Expr::Field(e) => iter_expr(&mut e.base),
        Expr::ForLoop(e) => Box::new(
            iter_pat(&mut e.pat)
                .chain(iter_expr(&mut e.expr))
                .chain(iter_block(e.body.stmts.iter_mut())),
        ),
        Expr::Group(e) => iter_expr(&mut e.expr),
        Expr::If(e) => Box::new(
            iter_expr(&mut e.cond)
                .chain(iter_block(e.then_branch.stmts.iter_mut()))
                .chain(e.else_branch.iter_mut().flat_map(|(_, x)| iter_expr(x))),
        ),
        Expr::Index(e) => Box::new(
            vec![&mut *e.expr, &mut *e.index]
                .into_iter()
                .flat_map(iter_expr),
        ),
        Expr::Infer(_) => Box::new(empty()),
        Expr::Let(e) => Box::new(iter_pat(&mut e.pat).chain(iter_expr(&mut e.expr))),
        Expr::Lit(_) => Box::new(empty()),
        Expr::Loop(e) => iter_block(e.body.stmts.iter_mut()),
        Expr::Macro(_) => Box::new(empty()),
        Expr::Match(e) => Box::new(
            iter_expr(&mut e.expr).chain(
                e.arms
                    .iter_mut()
                    .flat_map(|arm| iter_pat(&mut arm.pat).chain(iter_expr(&mut arm.body))),
            ),
        ),
        Expr::MethodCall(e) => Box::new(
            iter_expr(&mut e.receiver)
                .chain(
                    e.turbofish
                        .iter_mut()
                        .flat_map(|x| x.args.iter_mut().flat_map(iter_generic_argument)),
                )
                .chain(e.args.iter_mut().flat_map(iter_expr)),
        ),
        Expr::Paren(e) => iter_expr(&mut e.expr),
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
        Expr::RawAddr(e) => iter_expr(&mut e.expr),
        Expr::Reference(e) => iter_expr(&mut e.expr),
        Expr::Repeat(e) => Box::new(iter_expr(&mut e.expr).chain(iter_expr(&mut e.len))),
        Expr::Return(e) => Box::new(e.expr.as_deref_mut().into_iter().flat_map(iter_expr)),
        Expr::Struct(e) => Box::new(
            e.qself
                .iter_mut()
                .flat_map(|q| iter_type(&mut q.ty))
                .chain(e.path.segments.iter_mut().flat_map(iter_path_segment))
                .chain(e.fields.iter_mut().flat_map(|e| iter_expr(&mut e.expr)))
                .chain(e.rest.as_deref_mut().into_iter().flat_map(iter_expr)),
        ),
        Expr::Try(e) => iter_expr(&mut e.expr),
        Expr::TryBlock(e) => iter_block(e.block.stmts.iter_mut()),
        Expr::Tuple(e) => Box::new(e.elems.iter_mut().flat_map(iter_expr)),
        Expr::Unary(e) => iter_expr(&mut e.expr),
        Expr::Unsafe(e) => iter_block(e.block.stmts.iter_mut()),
        Expr::Verbatim(_) => Box::new(empty()),
        Expr::While(e) => {
            Box::new(iter_expr(&mut e.cond).chain(iter_block(e.body.stmts.iter_mut())))
        }
        Expr::Yield(e) => Box::new(e.expr.as_deref_mut().into_iter().flat_map(iter_expr)),
        _ => Box::new(empty()),
    }
}

fn iter_pat(pat: &mut Pat) -> Iter<'_> {
    match pat {
        Pat::Const(p) => iter_block(p.block.stmts.iter_mut()),
        Pat::Guard(p) => Box::new(iter_pat(&mut p.pat).chain(iter_expr(&mut p.guard))),
        Pat::Ident(p) => Box::new(p.subpat.iter_mut().flat_map(|x| iter_pat(&mut x.1))),
        Pat::Lit(_) => Box::new(empty()),
        Pat::Macro(_) => Box::new(empty()),
        Pat::Or(p) => Box::new(p.cases.iter_mut().flat_map(iter_pat)),
        Pat::Paren(p) => iter_pat(&mut p.pat),
        Pat::Path(p) => Box::new(
            p.qself
                .iter_mut()
                .flat_map(|q| iter_type(&mut q.ty))
                .chain(p.path.segments.iter_mut().flat_map(iter_path_segment)),
        ),
        Pat::Range(p) => Box::new(
            p.start
                .iter_mut()
                .flat_map(|e| iter_expr(&mut *e))
                .chain(p.end.iter_mut().flat_map(|e| iter_expr(&mut *e))),
        ),
        Pat::Reference(p) => iter_pat(&mut p.pat),
        Pat::Rest(_) => Box::new(empty()),
        Pat::Slice(p) => Box::new(p.elems.iter_mut().flat_map(iter_pat)),
        Pat::Struct(p) => Box::new(
            p.qself
                .iter_mut()
                .flat_map(|q| iter_type(&mut q.ty))
                .chain(p.path.segments.iter_mut().flat_map(iter_path_segment))
                .chain(p.fields.iter_mut().flat_map(|f| iter_pat(&mut f.pat))),
        ),
        Pat::Tuple(p) => Box::new(p.elems.iter_mut().flat_map(iter_pat)),
        Pat::TupleStruct(p) => Box::new(
            p.qself
                .iter_mut()
                .flat_map(|q| iter_type(&mut q.ty))
                .chain(p.path.segments.iter_mut().flat_map(iter_path_segment))
                .chain(p.elems.iter_mut().flat_map(iter_pat)),
        ),
        Pat::Type(p) => Box::new(iter_pat(&mut p.pat).chain(iter_type(&mut p.ty))),
        Pat::Verbatim(_) => Box::new(empty()),
        Pat::Wild(_) => Box::new(empty()),
        _ => Box::new(empty()),
    }
}

fn iter_generic_param(generic: &mut GenericParam) -> Iter<'_> {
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

fn iter_return_type(return_type: &mut ReturnType) -> Iter<'_> {
    match return_type {
        ReturnType::Default => Box::new(empty()),
        ReturnType::Type(_, ty) => iter_type(ty),
    }
}

fn iter_path_segment(segment: &mut syn::PathSegment) -> Iter<'_> {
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

fn iter_generic_argument(arg: &mut syn::GenericArgument) -> Iter<'_> {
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

fn iter_type_param_bound(type_param_bound: &mut TypeParamBound) -> Iter<'_> {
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

fn iter_sig(sig: &mut Signature) -> impl Iterator<Item = AnyItemMut<'_>> {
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

fn iter_type(ty: &mut Type) -> Iter<'_> {
    match ty {
        Type::Array(t) => Box::new(iter_type(&mut t.elem).chain(iter_expr(&mut t.len))),
        Type::FnPtr(t) => Box::new(
            t.lifetimes
                .iter_mut()
                .flat_map(|lt| lt.lifetimes.iter_mut().flat_map(iter_generic_param))
                .chain(t.inputs.iter_mut().flat_map(|a| iter_type(&mut a.ty)))
                .chain(iter_return_type(&mut t.output)),
        ),
        Type::Group(t) => iter_type(&mut t.elem),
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
        Type::TraitObject(t) => Box::new(t.bounds.iter_mut().flat_map(iter_type_param_bound)),
        Type::Tuple(t) => Box::new(t.elems.iter_mut().flat_map(iter_type)),
        Type::Verbatim(_) => Box::new(empty()),
        _ => Box::new(empty()),
    }
}

impl<'a> AnyItemMut<'a> {
    pub fn iter_children_mut(self) -> Box<dyn Iterator<Item = Self> + 'a> {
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
            })) => Box::new(items.iter_mut().map(Self::Item)),
            Self::Trait(TraitItem::Fn(TraitItemFn {
                default: Some(block),
                sig,
                ..
            })) => Box::new(iter_sig(sig).chain(iter_block(block.stmts.iter_mut()))),
            Self::Impl(ImplItem::Fn(x)) => {
                Box::new(iter_sig(&mut x.sig).chain(iter_block(x.block.stmts.iter_mut())))
            }
            Self::Closure(closure) => Box::new(
                closure
                    .inputs
                    .iter_mut()
                    .flat_map(iter_pat)
                    .chain(iter_return_type(&mut closure.output))
                    .chain(iter_expr(&mut closure.body)),
            ),
            Self::Async(expr_async) => iter_block(expr_async.block.stmts.iter_mut()),
            Self::Item(_) => Box::new(empty()),
            Self::Trait(_) => Box::new(empty()),
            Self::Impl(_) => Box::new(empty()),
        }
    }
}
