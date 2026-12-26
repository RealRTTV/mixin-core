use std::error::Error;

use itertools::Either;
use syn::Expr;
use syn::File;
use syn::Item;
use syn::Local;
use syn::Stmt;
use syn::Type;
use syn::TypePath;

use crate::PathExt;
use crate::PathSegment;
use crate::PathWithOrdinal;
use crate::TypePathSegment;

pub struct AdditionalItemInfo {
    pub parent_path: PathWithOrdinal,
}

pub trait PathLookup {
    type Error: Error;

    /// Opens a path in the lookup's storage, returning the item associated with that path.
    ///
    /// # Examples
    /// ```rust
    /// // my_dependency/src/lib.rs
    /// fn main() { ... }
    /// ```
    ///
    /// ```rust
    /// let main_function = path_lookup.item_at_path(syn::parse_quote!(my_dependency::main))?;
    /// ```
    ///
    /// Will fail if the path
    fn item_at_path(
        &mut self,
        item: PathWithOrdinal,
    ) -> Result<(&mut syn::Item, AdditionalItemInfo), Self::Error>;

    /// Opens a path in the lookup's storage, returning an iterator of the siblings to an item (including the item itself)
    ///
    /// # Examples
    /// ```rust
    /// // my_dependency/src/lib.rs
    /// fn foo() { ... }
    /// fn bar() { ... }
    /// fn baz() { ... }
    /// ```
    ///
    /// ```rust
    /// let fn_names =
    ///     path_lookup.children_items_at_path(syn::parse_quote!(my_dependency))?
    ///     .map(|f| f.sig.ident.to_string())
    ///     .collect_vec();
    ///
    /// assert_eq!(fn_names, vec!["foo".to_owned(), "bar".to_owned(), "baz".to_owned()]);
    /// ```
    fn children_items_at_path(
        &mut self,
        path: crate::PathWithOrdinal,
    ) -> Result<impl Iterator<Item = &mut syn::Item>, Self::Error>;

    /// Opens a path in the lookup's storage, inserting an item at the end of it.
    ///
    /// # Examples
    /// ```rust
    /// // my_dependency/src/lib.rs
    /// fn foo() { ... }
    /// ```
    ///
    /// path_lookup.insert_item_at_path(parse_quote!(my_dependency), parse_quote!(fn bar() { ... }))?;
    fn insert_item_at_path(
        &mut self,
        path: PathWithOrdinal,
        item: syn::Item,
    ) -> Result<(), Self::Error>;

    fn save_files(&mut self) -> Result<(), Self::Error>;
}

/// Note: Multiple items can match a segment
pub fn segment_matches_item(segment: &PathSegment, item: &Item) -> bool {
    use Item as I;
    use PathSegment as S;
    use syn::PathArguments as A;
    use syn::PathSegment as sS;

    match item {
        I::Const(x)
            if let S::Typical(sS {
                ident,
                arguments: A::None,
            }) = segment =>
        {
            &x.ident == ident
        }
        I::Enum(x)
            if let S::Typical(sS {
                ident,
                arguments: A::None,
            }) = segment =>
        {
            &x.ident == ident
        }
        I::ExternCrate(x)
            if let S::Typical(sS {
                ident,
                arguments: A::None,
            }) = segment =>
        {
            &x.ident == ident
        }
        I::Mod(x)
            if let S::Typical(sS {
                ident,
                arguments: A::None,
            }) = segment =>
        {
            &x.ident == ident
        }
        I::Static(x)
            if let S::Typical(sS {
                ident,
                arguments: A::None,
            }) = segment =>
        {
            &x.ident == ident
        }
        I::Struct(x)
            if let S::Typical(sS {
                ident,
                arguments: _,
            }) = segment =>
        {
            &x.ident == ident
        }
        I::Trait(x)
            if let S::Typical(sS {
                ident,
                arguments: A::None,
            }) = segment =>
        {
            &x.ident == ident
        }
        I::Fn(x)
            if let S::Typical(sS {
                ident,
                arguments: A::None,
            }) = segment =>
        {
            &x.sig.ident == ident
        }
        I::ForeignMod(_) => false, // *barely* not necessary for #[accessible] :)
        I::Impl(x) => match (x.trait_.as_ref(), segment) {
            (
                Some((item_trait, _)),
                S::Type(TypePathSegment {
                    type_: path_type,
                    trait_: Some(path_trait),
                    ..
                }),
            ) => item_trait.ends_with(&path_trait) && &x.self_ty == path_type,
            (None, S::Typical(struct_)) => {
                Type::Path(TypePath {
                    attrs: vec![],
                    qself: None,
                    path: syn::Path {
                        leading_colon: None,
                        segments: std::iter::once(struct_.clone()).collect(),
                    },
                }) == *x.self_ty
            }
            (
                None,
                S::Type(TypePathSegment {
                    type_,
                    as_token: None,
                    ..
                }),
            ) => &x.self_ty == type_,
            _ => false,
        },
        I::Macro(_) => false, // ? consider
        I::TraitAlias(x)
            if let S::Typical(sS {
                ident,
                arguments: A::None,
            }) = segment =>
        {
            &x.ident == ident
        }
        I::Type(x)
            if let S::Typical(sS {
                ident,
                arguments: A::None,
            }) = segment =>
        {
            &x.ident == ident
        }
        I::Union(x)
            if let S::Typical(sS {
                ident,
                arguments: A::None,
            }) = segment =>
        {
            &x.ident == ident
        }
        I::Use(_) => false, // yeah no use path resolution, intentional choice.
        _ => false,
    }
}

pub fn iter_children_mut<'a>(
    item: Either<&'a mut Item, &'a mut File>,
) -> Box<dyn Iterator<Item = &'a mut Item> + 'a> {
    fn iter_block<'a>(
        stmts: std::slice::IterMut<'a, Stmt>,
    ) -> Box<dyn Iterator<Item = &'a mut Item> + 'a> {
        Box::new(stmts.flat_map(|stmt| match stmt {
            Stmt::Local(Local {
                init: Some(init), ..
            }) => iter_expr(init.expr.as_mut()),
            Stmt::Item(item) => Box::new(core::iter::once(item)),
            Stmt::Expr(expr, _) => iter_expr(expr),
            _ => Box::new(core::iter::empty()),
        }))
    }

    fn iter_expr<'a>(expr: &'a mut Expr) -> Box<dyn Iterator<Item = &'a mut Item> + 'a> {
        // todo: also Pat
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
            Expr::Break(e) => e
                .expr
                .as_deref_mut()
                .map_or_else(|| Box::new(core::iter::empty()), iter_expr),
            Expr::Call(e) => {
                Box::new(iter_expr(&mut *e.func).chain(e.args.iter_mut().flat_map(iter_expr)))
            }
            Expr::Cast(e) => iter_expr(&mut *e.expr),
            Expr::Closure(e) => iter_expr(&mut *e.body),
            Expr::Const(e) => iter_block(e.block.stmts.iter_mut()),
            Expr::Continue(_) => Box::new(core::iter::empty()),
            Expr::Field(e) => iter_expr(&mut *e.base),
            Expr::ForLoop(e) => {
                Box::new(iter_expr(&mut *e.expr).chain(iter_block(e.body.stmts.iter_mut())))
            }
            Expr::Group(e) => iter_expr(&mut *e.expr),
            Expr::If(e) => Box::new(
                iter_expr(&mut *e.cond)
                    .chain(iter_block(e.then_branch.stmts.iter_mut()))
                    .chain(
                        e.else_branch
                            .as_mut()
                            .map_or_else::<Box<dyn Iterator<Item = &'a mut Item>>, _, _>(
                                || Box::new(core::iter::empty()),
                                |x| iter_expr(&mut x.1),
                            ),
                    ),
            ),
            Expr::Index(e) => Box::new(
                vec![&mut *e.expr, &mut *e.index]
                    .into_iter()
                    .flat_map(iter_expr),
            ),
            Expr::Infer(_) => Box::new(core::iter::empty()),
            Expr::Let(e) => iter_expr(&mut *e.expr),
            Expr::Lit(_) => Box::new(core::iter::empty()),
            Expr::Loop(e) => iter_block(e.body.stmts.iter_mut()),
            Expr::Macro(_) => Box::new(core::iter::empty()),
            Expr::Match(e) => Box::new(
                iter_expr(&mut e.expr)
                    .chain(e.arms.iter_mut().flat_map(|arm| iter_expr(&mut *arm.body))),
            ),
            Expr::MethodCall(e) => {
                Box::new(iter_expr(&mut *e.receiver).chain(e.args.iter_mut().flat_map(iter_expr)))
            } // todo: add turbofish constant expressions
            Expr::Paren(e) => iter_expr(&mut *e.expr),
            Expr::Path(_) => Box::new(core::iter::empty()), // todo, turbofish constant expressions
            Expr::Range(e) => Box::new(
                e.start
                    .as_deref_mut()
                    .map_or_else(|| Box::new(core::iter::empty()), iter_expr)
                    .chain(
                        e.end
                            .as_deref_mut()
                            .map_or_else(|| Box::new(core::iter::empty()), iter_expr),
                    ),
            ),
            Expr::RawAddr(e) => iter_expr(&mut *e.expr),
            Expr::Reference(e) => iter_expr(&mut *e.expr),
            Expr::Repeat(e) => Box::new(iter_expr(&mut *e.expr).chain(iter_expr(&mut *e.len))),
            Expr::Return(e) => e
                .expr
                .as_deref_mut()
                .map_or_else(|| Box::new(core::iter::empty()), iter_expr),
            Expr::Struct(e) => Box::new(
                e.fields
                    .iter_mut()
                    .flat_map(|e| iter_expr(&mut e.expr))
                    .chain(
                        e.rest
                            .as_deref_mut()
                            .map_or_else(|| Box::new(core::iter::empty()), iter_expr),
                    ),
            ), // todo, turbofish constant expressions
            Expr::Try(e) => iter_expr(&mut *e.expr),
            Expr::TryBlock(e) => iter_block(e.block.stmts.iter_mut()),
            Expr::Tuple(e) => Box::new(e.elems.iter_mut().flat_map(iter_expr)),
            Expr::Unary(e) => iter_expr(&mut *e.expr),
            Expr::Unsafe(e) => iter_block(e.block.stmts.iter_mut()),
            Expr::Verbatim(_) => Box::new(core::iter::empty()),
            Expr::While(e) => {
                Box::new(iter_expr(&mut *e.cond).chain(iter_block(e.body.stmts.iter_mut())))
            }
            Expr::Yield(e) => e
                .expr
                .as_deref_mut()
                .map_or_else(|| Box::new(core::iter::empty()), iter_expr),
            _ => Box::new(core::iter::empty()),
        }
    }

    match item {
        Either::Left(Item::Fn(x)) => iter_block(x.block.stmts.iter_mut()),
        Either::Left(Item::ForeignMod(_)) => todo!(), // todo-ish
        // Either::Left(Item::Impl(x)) => Iter::Slice(x.items.iter_mut()), // todo
        Either::Left(Item::Mod(x)) => {
            if let Some(x) = &mut x.content {
                Box::new(x.1.iter_mut())
            } else {
                Box::new(core::iter::empty())
            }
        }
        // Either::Left(Item::Trait(x)) => Iter::Slice(x.items.iter_mut()), // todo
        Either::Right(file) => Box::new(file.items.iter_mut()),
        _ => Box::new(core::iter::empty()),
    }
}

/// (Item, parent_ordinal)
pub fn item_for_path_within_file(
    PathWithOrdinal { path, mut ordinal }: PathWithOrdinal,
    file: &mut File,
) -> Option<(&mut Item, usize)> {
    let segments_owned: Vec<PathSegment> = path.segments.into_iter().collect::<Vec<_>>();
    let (segment, rest) = segments_owned.split_first()?;
    let mut parent_ordinal = 0;

    for item in &mut file.items {
        if segment_matches_item(segment, item) {
            if let Some(item) =
                item_for_path_within_file0(rest, &mut ordinal, &mut parent_ordinal, item)
            {
                if ordinal == 0 {
                    return Some((item, parent_ordinal));
                } else {
                    ordinal = ordinal.saturating_sub(1);
                }
            }
        }
    }

    if rest.is_empty() {
        parent_ordinal += 1;
    }

    None
}

pub fn item_for_path_within_file0<'a>(
    path: &[PathSegment],
    ordinal: &mut usize,
    parent_ordinal: &mut usize,
    item: &'a mut Item,
) -> Option<&'a mut Item> {
    let Some((segment, rest)) = path.split_first() else {
        return Some(item);
    };

    for item in iter_children_mut(Either::Left(item)) {
        if segment_matches_item(segment, item) {
            if let Some(item) = item_for_path_within_file0(rest, ordinal, parent_ordinal, item) {
                if *ordinal == 0 {
                    return Some(item);
                } else {
                    *ordinal = ordinal.saturating_sub(1);
                }
            }
        }
    }

    if rest.is_empty() {
        *parent_ordinal += 1;
    }
    
    None
}
