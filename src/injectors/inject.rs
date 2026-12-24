use proc_macro2::TokenStream;
use serde::Deserialize;

use crate::{at::At, injectors::{inject::err::ParseInjectError, item::InjectorItemTrait}, serde::from_tokens};

#[derive(Debug, Clone)]
pub struct InjectMixin {
    item_fn: syn::ItemFn,
    target_functions: Vec<syn::Path>,
    at: At,
    failsoft: bool,
    priority: i32,
}

impl InjectorItemTrait for InjectMixin {
    const IDENT: &str = "inject";

    type ParseError = err::ParseInjectError;

    fn parse_from_fn(item_fn: syn::ItemFn, attribute_contents: TokenStream) -> Result<Self, Self::ParseError> where Self: Sized {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct InjectAttribute {
            #[serde(rename = "function", deserialize_with = "crate::serde::deserialize_one_or_more_paths")]
            target_functions: Vec<syn::Path>,
            #[serde(deserialize_with = "crate::at::deserialize_at")]
            at: At,
            #[serde(default)]
            failsoft: bool,
            #[serde(default)]
            priority: i32,
        }

        let InjectAttribute { target_functions, at, failsoft, priority } = from_tokens(attribute_contents).map_err(ParseInjectError::InvalidAttribute)?;
        
        Ok(Self {
            item_fn,
            target_functions,
            at,
            failsoft,
            priority,
        })
    }
}

pub mod err {
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum ParseInjectError {
        #[error("Invalid #[inject(..)] attribute: {0}")]
        InvalidAttribute(toml::de::Error),
    }
}
