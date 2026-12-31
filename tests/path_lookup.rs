#![allow(dead_code)]

use std::process::Command;

use base64::prelude::*;
use mixin_core::err::ItemForPathWithinFileError;
use mixin_core::err::TryInsertItemError;
use mixin_core::file::ParsedMixinFile;
use mixin_core::path_lookup::PathLookup;
use mixin_core::syn::AnyItem;
use mixin_core::syn::AnyItemMut;
use mixin_core::syn::Path;
use mixin_core::syn::PathExt;
use mixin_core::syn::item_for_path_within_file;
use quote::ToTokens;
use syn::File;
use syn::parse_quote;
use thiserror::Error;

pub struct SimpleFakePathLookup {
    base_path: Path,
    file: File,
}

impl SimpleFakePathLookup {
    #[must_use]
    pub(crate) fn new(base_path: Path, contents: &str) -> Self {
        let file = syn::parse_file(contents).unwrap();
        Self { base_path, file }
    }
}

#[derive(Debug, Error)]
pub enum SimpleFakePathLookupError {
    #[error("Unknown path `{}`, expected something starting with `{}`", .path.to_token_stream(), .base_path.to_token_stream())]
    InvalidPrefix { path: Path, base_path: Path },
    #[error("No item exists under {}", .0.to_token_stream())]
    ItemDidNotExist(Path),
    #[error(transparent)]
    SearchFileError(#[from] ItemForPathWithinFileError),
    #[error("{0}")]
    Custom(String),
    #[error(transparent)]
    InvalidItemKind(#[from] TryInsertItemError),
}

impl PathLookup for SimpleFakePathLookup {
    type Error = SimpleFakePathLookupError;

    fn item_at_path(&mut self, path: &Path) -> Result<AnyItemMut<'_>, Self::Error> {
        if !path.starts_with(&self.base_path) {
            return Err(SimpleFakePathLookupError::InvalidPrefix {
                path: path.clone(),
                base_path: self.base_path.clone(),
            });
        }

        let path = path.clone().strip_prefix(&self.base_path);

        let item = item_for_path_within_file(path.clone(), &mut self.file)?
            .ok_or(SimpleFakePathLookupError::ItemDidNotExist(path))?;
        Ok(item)
    }

    fn children_items_at_path(
        &mut self,
        path: &Path,
    ) -> Result<impl Iterator<Item = AnyItemMut<'_>>, Self::Error> {
        if !path.starts_with(&self.base_path) {
            return Err(SimpleFakePathLookupError::InvalidPrefix {
                path: path.clone(),
                base_path: self.base_path.clone(),
            });
        }

        let path = path.clone().strip_prefix(&self.base_path);

        Ok(item_for_path_within_file(path.clone(), &mut self.file)?
            .ok_or(SimpleFakePathLookupError::ItemDidNotExist(path))?
            .iter_children_mut())
    }

    fn insert_item_at_path(&mut self, path: Path, item: AnyItem) -> Result<(), Self::Error> {
        if !path.starts_with(&self.base_path) {
            return Err(SimpleFakePathLookupError::InvalidPrefix {
                path,
                base_path: self.base_path.clone(),
            });
        }

        let path = path.strip_prefix(&self.base_path);

        let mut parent = item_for_path_within_file(path.clone(), &mut self.file)?
            .ok_or(SimpleFakePathLookupError::ItemDidNotExist(path))?;

        parent.try_insert_item(item)?;

        Ok(())
    }

    fn finish(&mut self) -> Result<(), Self::Error> {
        println!("{}", prettyplease::unparse(&self.file));
        Ok(())
    }

    fn custom_err(msg: impl core::fmt::Display) -> Self::Error {
        SimpleFakePathLookupError::Custom(msg.to_string())
    }
}

fn run_file(file: syn::File, expected_stdout: &str) {
    let filename = format!(
        "mixin-core-test-{}",
        BASE64_URL_SAFE_NO_PAD.encode(rand::random_iter::<u8>().take(12).collect::<Vec<_>>())
    );
    let file_contents = prettyplease::unparse(&file);
    std::fs::write(format!("/tmp/{filename}.rs"), file_contents).unwrap();
    let output = Command::new("/bin/bash")
        .arg("-c")
        .arg(format!(
            "rustc --edition 2024 /tmp/{filename}.rs -o /tmp/{filename} && /tmp/{filename}"
        ))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "Mixin Unsuccessful:\nstdout:\n{stdout}\n\nstderr:\n{stderr}"
    );
    assert_eq!(stdout, expected_stdout);
}

/// # Panics
/// 1. Fails to parse mixin file
/// 2. Fails to apply mixin file
/// 3. Fails to compile output file
/// 4. Wrong output for output file
pub fn try_apply_mixin(mixins: &str, src: &str, expected_output: &str) {
    let _ = env_logger::builder()
        .filter_level(log::LevelFilter::Warn)
        .try_init();
    let file = syn::parse_file(mixins).unwrap();
    let source_file = SimpleFakePathLookup::new(parse_quote!(dep), src);
    let mixin_file = ParsedMixinFile::parse_from_file(file).unwrap();
    let file = mixin_file.apply(source_file).unwrap().file;
    run_file(file, expected_output);
}
