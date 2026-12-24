use serde::Deserialize;

use crate::{apply_ctx::ApplyCtx, injectors::item::{InjectorItem, err::ParseInjectorError}, serde::from_tokens_or_inline};

#[derive(Debug, Clone)]
pub struct ParsedMixinFile {
    target: syn::Path,
    priority: i32,
    // shadow_items: Vec<ShadowItem>,
    injector_items: Vec<InjectorItem>,
}

impl ParsedMixinFile {
    pub fn parse_from_file(file: syn::File) -> Result<Self, err::ParseMixinFileError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct MixinAttribute {
            #[serde(deserialize_with = "crate::serde::deserialize_one_syn")]
            target: syn::Path,
            #[serde(default)]
            priority: i32,
        }
        
        let mixin_attr = file
            .attrs
            .into_iter()
            .nth(0)
            .filter(|attr| attr.path().is_ident("mixin"))
            .and_then(|attr| attr.meta.require_list().ok().cloned())
            .ok_or(err::ParseMixinFileError::NoAttribute)?;

        let MixinAttribute { target, priority } = from_tokens_or_inline(mixin_attr.tokens, "target").map_err(err::ParseMixinFileError::InvalidAttribute)?;

        let injector_items: Vec<InjectorItem> = file.items.into_iter().map(InjectorItem::parse_from_item).collect::<Result<Vec<InjectorItem>, ParseInjectorError>>()?;

        Ok(Self {
            target,
            priority,
            // shadow_items,
            injector_items,
        })
    }

    pub fn apply(mut self, file: syn::File) -> Result<syn::File, err::ApplyMixinFileError> {
        self.injector_items.sort_by(|a, b| b.priority().cmp(&a.priority()));
        let mut ctx = ApplyCtx::new(file);
        for injector in self.injector_items {
            injector.inject(&mut ctx)?;
        }
        Ok(ctx.into_file())
    }
}

mod err {
    use thiserror::Error;
    use crate::injectors::item::err::{ApplyInjectorError, ParseInjectorError};

    #[derive(Debug, Error)]
    pub enum ParseMixinFileError {
        #[error("Expected a leading #![mixin(..)] module attribute.")]
        NoAttribute,
        #[error("Invalid #![mixin(..)] attribute: {0}")]
        InvalidAttribute(toml::de::Error),
        #[error(transparent)]
        Injector(#[from] ParseInjectorError),
    }

    #[derive(Debug, Error)]
    pub enum ParseMixinFileItemError {
        #[error(transparent)]
        Injector(#[from] ParseInjectorError),
    }

    #[derive(Debug, Error)]
    pub enum ApplyMixinFileError {
        #[error(transparent)]
        Injector(#[from] ApplyInjectorError),
    }
}
