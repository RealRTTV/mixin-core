use std::error::Error;

use proc_macro2::TokenStream;
use syn::Attribute;
use syn::Block;
use syn::FnModifiers;
use syn::Item;
use syn::ItemFn;
use syn::Meta;
use syn::MetaList;
use syn::Signature;
use syn::Visibility;

use crate::at::attr::At;
use crate::at::target_item::TargetItem;
use crate::injectors::inject::InjectInjector;
use crate::injectors::item::err::ApplyInjectorError;
use crate::injectors::item::err::ParseInjectorError;
use crate::path_lookup::ApplyCtx;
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
    fn priority(&self) -> i32;

    #[must_use]
    fn at(&self) -> &At;

    #[must_use]
    fn functions(&self) -> &[TargetItem];

    type ApplyError: Error + Into<ApplyInjectorError>;

    fn inject_at_head(
        &self,
        block: &mut Block,
        vis: &Visibility,
        sig: &Signature,
        modifiers: &FnModifiers,
    ) -> Result<(), Self::ApplyError>;

    fn into_injector_fn(self) -> ItemFn;
}

impl InjectorItem {
    pub fn parse_from_item(item: syn::Item) -> Result<Self, err::ParseInjectorError> {
        Ok(match item {
            Item::Fn(item_fn) => {
                if item_fn.attrs.iter().any(InjectorItem::is_injector_attr) {
                    InjectorItem::parse_from_fn(item_fn)?
                } else {
                    todo!()
                }
            }
            _ => todo!(),
        })
    }

    #[must_use]
    pub fn is_injector_attr(attr: &syn::Attribute) -> bool {
        if let Some(ident) = attr.meta.path().get_ident() {
            matches!(&*ident.to_string(), InjectInjector::IDENT)
        } else {
            false
        }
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
            InjectInjector::IDENT => InjectorItem::Inject(
                InjectInjector::parse_from_fn(item_fn, tokens)
                    .map_err(Into::<err::ParseInjectorError>::into)?,
            ),
            injector => panic!("Encountered an unknown injector '{injector}'"),
        })
    }

    pub fn inject<P: PathLookup>(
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
    pub fn priority(&self) -> i32 {
        match self {
            InjectorItem::Inject(x) => x.priority(),
        }
    }

    #[must_use]
    pub fn at(&self) -> &At {
        match self {
            InjectorItem::Inject(x) => x.at(),
        }
    }

    #[must_use]
    pub fn functions(&self) -> &[TargetItem] {
        match self {
            InjectorItem::Inject(x) => x.functions(),
        }
    }

    pub fn inject_at_head(
        &self,
        block: &mut Block,
        vis: &Visibility,
        sig: &Signature,
        modifiers: &FnModifiers,
    ) -> Result<(), err::ApplyInjectorError> {
        Ok(match self {
            InjectorItem::Inject(x) => x.inject_at_head(block, vis, sig, modifiers)?,
        })
    }

    #[must_use]
    pub fn into_injector_fn(self) -> ItemFn {
        match self {
            InjectorItem::Inject(x) => x.into_injector_fn(),
        }
    }
}

pub mod err {
    use crate::at::attr::err::AtError;
    use crate::injectors::inject::err::ApplyInjectError;
    use crate::injectors::inject::err::ParseInjectError;
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum ParseInjectorError {
        #[error("Expected a list for the injector")]
        NotAList,
        #[error(transparent)]
        Inject(#[from] ParseInjectError),
    }

    #[derive(Debug, Error)]
    pub enum ApplyInjectorError {
        #[error(transparent)]
        At(#[from] AtError),
        #[error(transparent)]
        Inject(#[from] ApplyInjectError),
        #[error("Failed to lookup: {0}")]
        Lookup(String),
        #[error("Failed to insert mixin: {0}")]
        Insert(String),
    }
}
