use quote::ToTokens;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AtError {
    #[error("Cannot locate target item `{}`", .0.to_token_stream())]
    CannotLocateTarget(crate::syn::Path),
}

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

#[derive(Debug, Error)]
pub enum ParseInjectError {
    #[error("Invalid #[inject(..)] attribute: {0}")]
    InvalidAttribute(toml::de::Error),
}

#[derive(Debug, Error)]
pub enum ApplyInjectError {}

#[derive(Debug, Error)]
pub enum ParseInjectorError {
    #[error("Expected a list for the injector")]
    NotAList,
    #[error(transparent)]
    Inject(#[from] ParseInjectError),
    #[error("Unknown injector, expected a function with one of #[inject], #[modify_expr], etc")]
    UnknownInjector,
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

#[derive(Debug, Error)]
pub enum TryInsertItemError {
    #[error("Invalid item kind, expected {expected}, found {found}")]
    Failed {
        expected: &'static str,
        found: &'static str,
    },
}

#[derive(Debug, Error)]
pub enum ItemForPathWithinFileError {
    #[error(
        "Found multiple items matching the path, please use foo::bar#1 to indicate ordinals (1-indexed)"
    )]
    MultipleFound,
}
