mod any_item;
mod matches;
mod path;

pub use any_item::*;
pub use matches::*;
pub use path::*;
use syn::Block;
use syn::Expr;
use syn::ExprBlock;
use syn::Label;
use syn::Lifetime;
use syn::Stmt;
use syn::Token;
use syn::spanned::Spanned;
use syn::token::Brace;

/// Can cause regressions.
/// ## Examples
/// ```rs
/// fn print(x: &str) { println!("{x}"); }
/// fn borrow(x: &str) -> &str { x.strip_prefix("h").unwrap_or(x) }
///
/// fn example_ok() {
///     print(borrow(&String::from("hello")));
/// }
/// fn example_err() {
///     print({ borrow(&String::from("hello")) });
/// }
/// ```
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

pub(crate) fn into_block_expr_with_label(
    expr: &mut Expr,
    label: Lifetime,
) -> (&mut ExprBlock, Lifetime) {
    let block = into_block_expr(expr);
    let label = block.label.get_or_insert_with(|| Label { colon_token: Token![:](label.span()), name: label }).name.clone();
    (block, label)
}
