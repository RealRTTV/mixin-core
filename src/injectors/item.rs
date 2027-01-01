use core::error::Error;

use proc_macro2::TokenStream;
use syn::Attribute;
use syn::Expr;
use syn::ExprBlock;
use syn::Ident;
use syn::Item;
use syn::ItemFn;
use syn::Meta;
use syn::MetaList;
use syn::Stmt;

use crate::at::attr::At;
use crate::ctx::ApplyCtx;
use crate::err;
use crate::err::ApplyInjectorError;
use crate::err::ParseInjectorError;
use crate::injectors::inject::InjectInjector;
use crate::path_lookup::PathLookup;

#[derive(Debug, Clone)]
pub enum InjectorItem {
    Inject(InjectInjector),
}

pub trait InjectorItemTrait {
    const IDENT: &str;

    type ParseError: Error + Into<ParseInjectorError>;

    fn parse_from_fn(
        item_fn: ItemFn,
        attribute_contents: TokenStream,
    ) -> Result<Self, Self::ParseError>
    where
        Self: Sized;

    #[must_use]
    fn priority(&self) -> f64;

    #[must_use]
    fn at(&self) -> &At;

    #[must_use]
    fn items(&self) -> &[crate::syn::Path];

    type ApplyError: Error + Into<ApplyInjectorError>;

    /// Injects before an expression, typically via a: `({ injector(); }, $expr).1` format.
    ///
    /// # Returns
    /// The block created by the injector where it is called.
    fn inject_before_expr<'e>(
        &self,
        expr: &'e mut Expr,
        mixin_mod_name: &Ident,
        return_prefix: TokenStream,
    ) -> Result<&'e mut ExprBlock, Self::ApplyError>;

    /// Injects after an expression, typically via a: `($expr, { injector(); }).0` format.
    ///
    /// # Returns
    /// The block created by the injector where it is called.
    fn inject_after_expr<'e>(
        &self,
        expr: &'e mut Expr,
        mixin_mod_name: &Ident,
        return_prefix: TokenStream,
    ) -> Result<&'e mut ExprBlock, Self::ApplyError>;

    fn inject_into_stmt(
        &self,
        mixin_mod_name: &Ident,
        exit_prefix: TokenStream,
    ) -> Result<Stmt, Self::ApplyError>;

    fn injector_fn(&self) -> ItemFn;
}

impl InjectorItem {
    pub(crate) fn parse_from_item(item: syn::Item) -> Result<Self, err::ParseInjectorError> {
        Ok(match item {
            Item::Fn(item_fn) => {
                if item_fn.attrs.iter().any(Self::is_injector_attr) {
                    Self::parse_from_fn(item_fn)?
                } else {
                    todo!()
                }
            }
            _ => todo!(),
        })
    }

    #[must_use]
    pub(crate) fn is_injector_attr(attr: &syn::Attribute) -> bool {
        attr.meta
            .path()
            .get_ident()
            .is_some_and(|x| x == InjectInjector::IDENT)
    }

    fn parse_from_fn(item_fn: ItemFn) -> Result<Self, err::ParseInjectorError> {
        let Attribute {
            meta: Meta::List(MetaList { path, tokens, .. }),
            ..
        } = item_fn
            .attrs
            .iter()
            .find(|x| Self::is_injector_attr(x))
            .expect("No mixin attribute")
            .clone()
        else {
            return Err(err::ParseInjectorError::NotAList);
        };
        let ident = path.get_ident().expect("Expected path to be an ident");
        Ok(match &*ident.to_string() {
            InjectInjector::IDENT => Self::Inject(
                InjectInjector::parse_from_fn(item_fn, tokens)
                    .map_err(Into::<err::ParseInjectorError>::into)?,
            ),
            injector => panic!("Encountered an unknown injector '{injector}'"),
        })
    }

    pub(crate) fn inject<P: PathLookup>(
        self,
        ctx: &mut ApplyCtx<P>,
    ) -> Result<(), err::ApplyInjectorError> {
        let at = self.at().clone();
        at.inject(self, ctx)?;
        Ok(())
    }
}

impl InjectorItem {
    #[must_use]
    pub(crate) fn priority(&self) -> f64 {
        match self {
            Self::Inject(x) => x.priority(),
        }
    }

    #[must_use]
    pub(crate) fn at(&self) -> &At {
        match self {
            Self::Inject(x) => x.at(),
        }
    }

    #[must_use]
    pub(crate) fn items(&self) -> &[crate::syn::Path] {
        match self {
            Self::Inject(x) => x.items(),
        }
    }

    /// Injects before an expression, typically via a: `({ injector(); }, $expr).1` format.
    ///
    /// # Returns
    /// The block created by the injector where it is called.
    pub(crate) fn inject_before_expr<'e>(
        &self,
        expr: &'e mut Expr,
        mixin_mod_name: &Ident,
        return_prefix: TokenStream,
    ) -> Result<&'e mut ExprBlock, err::ApplyInjectorError> {
        Ok(match self {
            Self::Inject(x) => x.inject_before_expr(expr, mixin_mod_name, return_prefix)?,
        })
    }

    /// Injects after an expression, typically via a: `($expr, { injector(); }).0` format.
    ///
    /// # Returns
    /// The block created by the injector where it is called.
    pub(crate) fn inject_after_expr<'e>(
        &self,
        expr: &'e mut Expr,
        mixin_mod_name: &Ident,
        return_prefix: TokenStream,
    ) -> Result<&'e mut ExprBlock, err::ApplyInjectorError> {
        Ok(match self {
            Self::Inject(x) => x.inject_after_expr(expr, mixin_mod_name, return_prefix)?,
        })
    }

    pub(crate) fn inject_into_stmt(
        &self,
        mixin_mod_name: &Ident,
        exit_prefix: TokenStream,
    ) -> Result<Stmt, err::ApplyInjectorError> {
        Ok(match self {
            Self::Inject(x) => x.inject_into_stmt(mixin_mod_name, exit_prefix)?,
        })
    }

    #[must_use]
    pub(crate) fn injector_fn(&self) -> ItemFn {
        match self {
            Self::Inject(x) => x.injector_fn(),
        }
    }
}
