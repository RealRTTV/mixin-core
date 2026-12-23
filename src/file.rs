use serde::Deserialize;
use syn::Item;

use crate::injectors::item::InjectorItem;

#[derive(Debug, Clone)]
pub struct ParsedMixinFile {
    target: syn::Path,
    priority: i32,
    items: Vec<MixinFileItem>
}

#[derive(Debug, Clone)]
pub enum MixinFileItem {
    // Shadow(ShadowItem),
    Injector(InjectorItem),
}

impl ParsedMixinFile {
    pub fn parse_from_file(file: syn::File) -> Result<Self, err::ParseMixinFileError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct MixinAttribute {
            #[serde(deserialize_with = "crate::serde::deserialize_one_path")]
            target: syn::Path,
            #[serde(default)]
            priority: i32,
        }
        
        let mixin_attr = file
            .attrs
            .into_iter()
            .nth(0)
            .and_then(|attr| attr.meta.require_list().ok().cloned())
            .ok_or(err::ParseMixinFileError::NoAttribute)?;
        
        if !mixin_attr.path.is_ident("mixin") {
            return Err(err::ParseMixinFileError::NoAttribute);
        }

        let MixinAttribute { target, priority } = json5::from_str::<MixinAttribute>(&mixin_attr.tokens.to_string())
            .map_err(err::ParseMixinFileError::InvalidAttribute)?;

        let items = file.items.into_iter().map(MixinFileItem::parse_from_item).collect::<Result<Vec<MixinFileItem>, err::ParseMixinFileItemError>>()?;

        Ok(Self {
            target,
            priority,
            items,
        })
    }
}

impl MixinFileItem {
    pub fn parse_from_item(item: syn::Item) -> Result<Self, err::ParseMixinFileItemError> {
        Ok(match item {
            Item::Fn(item_fn) => {
                if item_fn.attrs.iter().any(InjectorItem::is_injector_attr) {
                    Self::Injector(InjectorItem::parse_from_fn(item_fn)?)
                } else {
                    todo!()
                }
            },
            _ => todo!(),
        })
    }
}

mod err {
    use thiserror::Error;

    use crate::injectors::item::err::ParseInjectorError;

    #[derive(Debug, Error)]
    pub enum ParseMixinFileError {
        #[error("Expected a leading #![mixin(..)] module attribute.")]
        NoAttribute,
        #[error("Invalid #![mixin(..)] attribute: {0}")]
        InvalidAttribute(json5::Error),
        #[error(transparent)]
        Item(#[from] ParseMixinFileItemError),
    }

    #[derive(Debug, Error)]
    pub enum ParseMixinFileItemError {
        #[error(transparent)]
        Injector(#[from] ParseInjectorError),
    }
}
