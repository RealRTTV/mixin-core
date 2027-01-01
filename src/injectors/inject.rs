use log::warn;
use proc_macro2::Span;
use proc_macro2::TokenStream;
use quote::format_ident;
use serde::Deserialize;
use syn::Block;
use syn::Expr;
use syn::ExprBlock;
use syn::Ident;
use syn::Index;
use syn::ItemFn;
use syn::Stmt;
use syn::Token;
use syn::Type;
use syn::parse_quote;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::token::Brace;
use syn::token::Paren;

use crate::at::attr::At;
use crate::err;
use crate::err::ApplyInjectError;
use crate::err::ParseInjectError;
use crate::injectors::item::InjectorItem;
use crate::injectors::item::InjectorItemTrait;
use crate::serde::from_tokens;

#[derive(Debug, Clone)]
pub struct InjectInjector {
    item_fn: syn::ItemFn,

    target_items: Vec<crate::syn::Path>,
    at: At,
    // failsoft: bool,
    priority: f64,
    cancellable: bool,
}

impl InjectInjector {
    fn generate_block(&self, mixin_mod_name: &Ident, return_prefix: TokenStream) -> ExprBlock {
        let name = &self.item_fn.sig.ident;

        let ci_name = format_ident!("{mixin_mod_name}_callback_info");
        let mut expr: Expr = parse_quote!(#mixin_mod_name::#name());

        if self.cancellable {
            if let syn::ReturnType::Type(_, ty) = &self.item_fn.sig.output
                && let Type::Path(path) = &**ty
                && path.qself.is_none()
                && path
                    .path
                    .segments
                    .last()
                    .is_some_and(|seg| seg.ident == "Option" && !seg.arguments.is_empty())
            {
                // good path
            } else {
                // todo: make sure this wraps **inside** `await = true` and `try = true`
                warn!(
                    "Expected an Option for the return type of a cancellable injector, if this is an error due to not actually parsing the underlying type, ignore this."
                );
            }

            expr = parse_quote!({
                if let ::core::option::Option::Some(#ci_name) = #expr { #return_prefix #ci_name; }
            });
        }

        ExprBlock {
            attrs: vec![],
            label: None,
            block: Block {
                brace_token: Brace(mixin_mod_name.span()),
                stmts: vec![Stmt::Expr(expr, None)],
            },
        }
    }
}

impl InjectorItemTrait for InjectInjector {
    const IDENT: &str = "inject";

    type ParseError = err::ParseInjectError;

    fn parse_from_fn(
        item_fn: syn::ItemFn,
        attribute_contents: TokenStream,
    ) -> Result<Self, Self::ParseError>
    where
        Self: Sized,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct InjectAttribute {
            #[serde(
                rename = "item",
                deserialize_with = "crate::serde::deserialize_one_or_more_syn"
            )]
            target_items: Vec<crate::syn::Path>,
            at: At,
            // #[serde(default)]
            // failsoft: bool,
            #[serde(default)]
            priority: f64,
            #[serde(default)]
            cancellable: bool,
        }

        let InjectAttribute {
            target_items,
            at,
            /*failsoft, */
            priority,
            cancellable,
        } = from_tokens(attribute_contents).map_err(ParseInjectError::InvalidAttribute)?;

        Ok(Self {
            item_fn,
            target_items,
            at,
            // failsoft,
            priority,
            cancellable,
        })
    }

    fn priority(&self) -> f64 {
        self.priority
    }

    fn at(&self) -> &At {
        &self.at
    }

    fn items(&self) -> &[crate::syn::Path] {
        &self.target_items
    }

    type ApplyError = ApplyInjectError;

    fn inject_before_expr<'e>(
        &self,
        expr: &'e mut Expr,
        mixin_mod_name: &Ident,
        return_prefix: TokenStream,
    ) -> Result<&'e mut ExprBlock, Self::ApplyError> {
        let block = self.generate_block(mixin_mod_name, return_prefix);
        let span = expr.span();

        let original_expr = core::mem::replace(
            expr,
            Expr::Field(syn::ExprField {
                attrs: vec![],
                base: Box::new(Expr::Tuple(syn::ExprTuple {
                    attrs: vec![],
                    paren_token: Paren(span),
                    elems: Punctuated::new(),
                })),
                dot_token: Token![.](span),
                member: syn::Member::Unnamed(Index { index: 1, span }),
            }),
        );

        let Expr::Field(expr_field) = expr else {
            unreachable!("`expr` is an ExprField")
        };
        let Expr::Tuple(expr_tuple) = &mut *expr_field.base else {
            unreachable!("`expr_field.base` is an ExprTuple")
        };
        expr_tuple.elems.push(Expr::Block(block));
        expr_tuple.elems.push(original_expr);

        let Expr::Block(block) = &mut expr_tuple.elems[0] else {
            unreachable!("`tuple.elems[0]` was just set to a block")
        };
        Ok(block)
    }

    fn inject_after_expr<'e>(
        &self,
        expr: &'e mut Expr,
        mixin_mod_name: &Ident,
        return_prefix: TokenStream,
    ) -> Result<&'e mut ExprBlock, Self::ApplyError> {
        let block = self.generate_block(mixin_mod_name, return_prefix);
        let span = expr.span();

        let original_expr = core::mem::replace(
            expr,
            Expr::Field(syn::ExprField {
                attrs: vec![],
                base: Box::new(Expr::Tuple(syn::ExprTuple {
                    attrs: vec![],
                    paren_token: Paren(span),
                    elems: Punctuated::new(),
                })),
                dot_token: Token![.](span),
                member: syn::Member::Unnamed(Index { index: 1, span }),
            }),
        );

        let Expr::Field(expr_field) = expr else {
            unreachable!("`expr` is an ExprField")
        };
        let Expr::Tuple(expr_tuple) = &mut *expr_field.base else {
            unreachable!("`expr_field.base` is an ExprTuple")
        };
        expr_tuple.elems.push(original_expr);
        expr_tuple.elems.push(Expr::Block(block));

        let Expr::Block(block) = &mut expr_tuple.elems[1] else {
            unreachable!("`tuple.elems[1]` was just set to a block")
        };
        Ok(block)
    }

    fn inject_into_stmt(
        &self,
        mixin_mod_name: &Ident,
        return_prefix: TokenStream,
    ) -> Result<Stmt, Self::ApplyError> {
        Ok(Stmt::Expr(
            Expr::Block(self.generate_block(mixin_mod_name, return_prefix)),
            None,
        ))
    }

    fn injector_fn(&self) -> ItemFn {
        let mut item_fn = self.item_fn.clone();

        item_fn
            .attrs
            .retain(|attr| !InjectorItem::is_injector_attr(attr));
        item_fn.vis = syn::Visibility::Public(Token![pub](Span::call_site()));
        item_fn
    }
}
