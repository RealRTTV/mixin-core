use syn::Block;
use syn::Expr;
use syn::ImplItem;
use syn::ImplItemConst;
use syn::ImplItemFn;
use syn::Item;
use syn::Local;
use syn::LocalInit;
use syn::Stmt;
use syn::TraitItem;
use syn::TraitItemConst;
use syn::TraitItemFn;

use crate::syn::AnyItemMut;

fn iter_stmt<'a>(stmt: &'a mut Stmt, f: &mut impl for<'b> FnMut(&'b mut Block, usize) -> usize) {
    match stmt {
        Stmt::Local(Local { init, .. }) => {
            if let Some(LocalInit { expr, diverge, .. }) = init {
                iter_expr(expr, f);
                if let Some((_, expr)) = diverge {
                    iter_expr(expr, f);
                }
            }
        }
        Stmt::Item(_) => {} // do not recurse into items
        Stmt::Expr(expr, _) => iter_expr(expr, f),
        Stmt::Macro(_) => {}
    }
}

fn iter_expr<'a>(expr: &'a mut Expr, f: &mut impl for<'b> FnMut(&'b mut Block, usize) -> usize) {
    match expr {
        Expr::Array(e) => e.elems.iter_mut().for_each(move |e| iter_expr(e, f)),
        Expr::Assign(e) => {
            iter_expr(&mut e.left, f);
            iter_expr(&mut e.right, f);
        }
        Expr::Async(_) => {} // don't recurse into expr_async
        Expr::Await(e) => iter_expr(&mut e.base, f),
        Expr::Binary(e) => {
            iter_expr(&mut e.left, f);
            iter_expr(&mut e.right, f);
        }
        Expr::Block(e) => iter_block(&mut e.block, f),
        Expr::Break(e) => {
            if let Some(e) = &mut e.expr {
                iter_expr(e, f);
            }
        }
        Expr::Call(e) => {
            iter_expr(&mut e.func, f);
            e.args.iter_mut().for_each(move |e| iter_expr(e, f));
        }
        Expr::Cast(e) => iter_expr(&mut e.expr, f),
        Expr::Closure(_) => {} // don't recurse into expr_closure
        Expr::Const(e) => iter_block(&mut e.block, f),
        Expr::Continue(_) => {}
        Expr::Field(e) => iter_expr(&mut e.base, f),
        Expr::ForLoop(e) => {
            iter_expr(&mut e.expr, f);
            iter_block(&mut e.body, f);
        }
        Expr::Group(e) => iter_expr(&mut e.expr, f),
        Expr::If(e) => {
            iter_expr(&mut e.cond, f);
            iter_block(&mut e.then_branch, f);
            if let Some((_, branch)) = e.else_branch.as_mut() {
                iter_expr(&mut *branch, f);
            }
        }
        Expr::Index(e) => {
            iter_expr(&mut e.expr, f);
            iter_expr(&mut e.index, f);
        }
        Expr::Infer(_) => {}
        Expr::Let(e) => iter_expr(&mut e.expr, f),
        Expr::Lit(_) => {}
        Expr::Loop(e) => iter_block(&mut e.body, f),
        Expr::Macro(_) => {}
        Expr::Match(e) => {
            iter_expr(&mut e.expr, f);
            e.arms.iter_mut().for_each(move |e| iter_expr(&mut e.body, f));
        }
        Expr::MethodCall(e) => {
            iter_expr(&mut e.receiver, f);
            e.args.iter_mut().for_each(move |e| iter_expr(e, f));
        }
        Expr::Paren(e) => iter_expr(&mut e.expr, f),
        Expr::Path(_) => {}
        Expr::Range(e) => {
            if let Some(expr) = &mut e.start {
                iter_expr(expr, f);
            }

            if let Some(expr) = &mut e.end {
                iter_expr(expr, f);
            }
        }
        Expr::RawAddr(e) => iter_expr(&mut e.expr, f),
        Expr::Reference(e) => iter_expr(&mut e.expr, f),
        Expr::Repeat(e) => {
            iter_expr(&mut e.expr, f);
            iter_expr(&mut e.len, f);
        }
        Expr::Return(e) => {
            if let Some(expr) = &mut e.expr {
                iter_expr(expr, f);
            }
        }
        Expr::Struct(_) => {}
        Expr::Try(e) => iter_expr(&mut e.expr, f),
        Expr::TryBlock(e) => iter_block(&mut e.block, f),
        Expr::Tuple(e) => e.elems.iter_mut().for_each(move |e| iter_expr(e, f)),
        Expr::Unary(e) => iter_expr(&mut e.expr, f),
        Expr::Unsafe(e) => iter_block(&mut e.block, f),
        Expr::Verbatim(_) => {}
        Expr::While(e) => {
            iter_expr(&mut e.cond, f);
            iter_block(&mut e.body, f);
        }
        Expr::Yield(e) => {
            if let Some(expr) = &mut e.expr {
                iter_expr(expr, f);
            }
        }
        _ => {}
    }
}

pub fn iter_block<'a>(block: &'a mut Block, f: &mut impl for<'b> FnMut(&'b mut Block, usize) -> usize) {
    let mut idx = 0;
    while idx < block.stmts.len() {
        idx = f(block, idx);
        // if let .. get_mut is necessary because `f` could theoretically decrease the length of block
        if let Some(stmt) = block.stmts.get_mut(idx) {
            iter_stmt(stmt, f);
        }
        idx += 1;
    }
}

fn iter_item<'a>(item: &'a mut Item, f: &mut impl for<'b> FnMut(&'b mut Block, usize) -> usize) {
    match item {
        Item::Const(i) => {
            // todo, types too
            iter_expr(&mut i.expr, f);
        }
        Item::Enum(_i) => todo!(), // todo: types
        Item::ExternCrate(_) => {}
        Item::Fn(i) => iter_block(&mut i.block, f),
        Item::ForeignMod(_) => todo!(), // todo: foreign mod
        Item::Impl(_i) => todo!(),       // todo: types
        Item::Macro(_i) => todo!(),
        Item::Mod(_i) => todo!(),
        Item::Static(i) => {
            // todo: types too
            iter_expr(&mut i.expr, f);
        }
        Item::Struct(_i) => todo!(),     // todo: types
        Item::Trait(_i) => todo!(),      // todo: types
        Item::TraitAlias(_i) => todo!(), // todo: types
        Item::Type(_i) => todo!(),       // todo: types
        Item::Union(_i) => todo!(),      // todo: types
        Item::Use(_) => {}
        Item::Verbatim(_) => {}
        _ => {}
    }
}

fn iter_trait_item<'a>(item: &'a mut TraitItem, f: &mut impl for<'b> FnMut(&'b mut Block, usize) -> usize) {
    match item {
        TraitItem::Const(TraitItemConst {
            default: Some((_, expr)),
            ..
        }) => iter_expr(expr, f), // todo: types
        TraitItem::Fn(TraitItemFn {
            default: Some(block),
            ..
        }) => iter_block(block, f), // todo: types
        TraitItem::Type(_) => todo!(), // todo: types
        TraitItem::Macro(_) => {}
        TraitItem::Verbatim(_) => {}
        _ => {}
    }
}

fn iter_impl_item<'a>(item: &'a mut ImplItem, f: &mut impl for<'b> FnMut(&'b mut Block, usize) -> usize) {
    match item {
        ImplItem::Const(ImplItemConst { expr, .. }) => iter_expr(expr, f), // todo: types
        ImplItem::Fn(ImplItemFn { block, .. }) => iter_block(block, f),    // todo: types
        ImplItem::Type(_) => todo!(),                                      // todo: types
        ImplItem::Macro(_) => {}
        ImplItem::Verbatim(_) => {}
        _ => {}
    }
}

impl AnyItemMut<'_> {
    /// it was not really feasible to do this as a lending iterator safely. if you think you can, give it a shot and send a PR, i'll happily merge.
    pub fn iter_stmts(self, f: &mut impl for<'b> FnMut(&'b mut Block, usize) -> usize) {
        match self {
            Self::File(_) => {} // do nothing, no stmts in a file
            Self::Item(item) => iter_item(item, f),
            Self::Trait(item) => iter_trait_item(item, f),
            Self::Impl(item) => iter_impl_item(item, f),
            Self::Closure(closure) => {
                // todo: types
                iter_expr(&mut closure.body, f);
            }
            Self::Async(block) => iter_block(&mut block.block, f),
        }
    }
}
