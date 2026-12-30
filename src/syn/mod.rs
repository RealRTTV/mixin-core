mod any_item;
mod matches;
mod path;

pub use any_item::*;
pub use matches::*;
pub use path::*;
use syn::Block;
use syn::Expr;
use syn::ExprBlock;
use syn::Stmt;
use syn::spanned::Spanned;
use syn::token::Brace;

/// Can cause regressions. Usage in closures is safe.
pub(crate) fn into_block_expr(expr: &mut Expr) -> &mut ExprBlock {
    if let Expr::Block(block) = expr {
        return block;
    }

    let block = ExprBlock {
        attrs: vec![],
        label: None,
        block: Block {
            brace_token: Brace(expr.span()),
            stmts: vec![],
        },
    };
    let old_expr = core::mem::replace(expr, Expr::Block(block));
    let Expr::Block(block) = expr else {
        unreachable!("Just set it to a block")
    };
    block.block.stmts.push(Stmt::Expr(old_expr, None));
    block
}