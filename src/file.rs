use crate::Path;
use crate::injectors::item::InjectorItem;
use crate::injectors::item::err::ParseInjectorError;
use crate::path_lookup::ApplyCtx;
use crate::path_lookup::PathLookup;

#[derive(Debug, Clone)]
pub struct ParsedMixinFile {
    /// Must correspond to a single file in the filetree.
    target: Path,
    // shadow_items: Vec<ShadowItem>,
    // normal_items: Vec<Item>,
    injector_items: Vec<InjectorItem>,
}

impl ParsedMixinFile {
    pub fn parse_from_file(file: syn::File) -> Result<Self, err::ParseMixinFileError> {
        let mixin_attr = file
            .attrs
            .into_iter()
            .nth(0)
            .filter(|attr| attr.path().is_ident("mixin"))
            .and_then(|attr| attr.meta.require_list().ok().cloned())
            .ok_or(err::ParseMixinFileError::NoAttribute)?;

        let target: Path =
            syn::parse::Parser::parse2(syn::Path::parse_mod_style, mixin_attr.tokens)
                .map_err(err::ParseMixinFileError::InvalidAttribute)?
                .into();

        let injector_items: Vec<InjectorItem> = file
            .items
            .into_iter()
            .map(InjectorItem::parse_from_item)
            .collect::<Result<Vec<InjectorItem>, ParseInjectorError>>()?;

        Ok(Self {
            target,
            // priority,
            // shadow_items,
            injector_items,
        })
    }

    pub fn apply<P: PathLookup>(mut self, path_lookup: P) -> Result<P, err::ApplyMixinFileError> {
        self.injector_items
            .sort_by(|a, b| b.priority().cmp(&a.priority()));
        let mut ctx = ApplyCtx::new(path_lookup, self.target);
        for injector in self.injector_items {
            injector.inject(&mut ctx)?;
        }
        Ok(ctx
            .finish()
            .map_err(|e| err::ApplyMixinFileError::Finish(e.to_string()))?)
    }
}

mod err {
    use crate::injectors::item::err::ApplyInjectorError;
    use crate::injectors::item::err::ParseInjectorError;
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum ParseMixinFileError {
        #[error("Expected a leading #![mixin(..)] module attribute.")]
        NoAttribute,
        #[error("Invalid #![mixin(..)] attribute: {0}")]
        InvalidAttribute(syn::Error),
        #[error(transparent)]
        Injector(#[from] ParseInjectorError),
    }

    #[derive(Debug, Error)]
    pub enum ApplyMixinFileError {
        #[error(transparent)]
        Injector(#[from] ApplyInjectorError),
        #[error("{0}")]
        Finish(String),
    }
}
