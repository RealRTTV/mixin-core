use std::error::Error;

use proc_macro2::TokenStream;
use syn::{Attribute, ItemFn, Meta, MetaList};

use crate::injectors::{inject::InjectMixin, item::err::ParseInjectorError};

#[derive(Debug, Clone)]
pub enum InjectorItem {
    Inject(InjectMixin),
}

pub trait InjectorItemTrait {
    const IDENT: &str;

    type ParseError: Error + Into<ParseInjectorError>;

    fn parse_from_fn(item_fn: ItemFn, attribute_contents: TokenStream) -> Result<Self, Self::ParseError> where Self: Sized;
}

impl InjectorItem {
    #[must_use]
    pub fn is_injector_attr(attr: &syn::Attribute) -> bool {
        if let Some(ident) = attr.meta.path().get_ident() {
            matches!(&*ident.to_string(), InjectMixin::IDENT)
        } else {
            false
        }
    }

    pub fn parse_from_fn(item_fn: ItemFn) -> Result<Self, err::ParseInjectorError> {
        let Attribute { meta: Meta::List(MetaList { path, tokens, .. }), .. } = item_fn.attrs.iter().find(|x| Self::is_injector_attr(x)).expect("No mixin attribute").clone() else { return Err(err::ParseInjectorError::NotAList) };
        let ident = path.get_ident().expect("Expected path to be an ident");
        Ok(match &*ident.to_string() {
            InjectMixin::IDENT => InjectorItem::Inject(InjectMixin::parse_from_fn(item_fn, tokens).map_err(Into::<err::ParseInjectorError>::into)?),
            injector => panic!("Encountered an unknown injector '{injector}'"),
        })
    }
}

pub mod err {
    use thiserror::Error;

    use crate::injectors::inject::err::ParseInjectError;

    #[derive(Debug, Error)]
    pub enum ParseInjectorError {
        #[error("Expected a list for the injector")]
        NotAList,
        #[error(transparent)]
        Inject(#[from] ParseInjectError),
    }
}
