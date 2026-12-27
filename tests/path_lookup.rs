#![allow(dead_code)]

use std::process::Command;

use base64::prelude::*;
use itertools::Either;
use mixin_core::Path;
use mixin_core::PathExt;
use mixin_core::file::ParsedMixinFile;
use mixin_core::path_lookup::AdditionalItemInfo;
use mixin_core::path_lookup::PathLookup;
use mixin_core::path_lookup::item_for_path_within_file;
use mixin_core::path_lookup::iter_children_mut;
use quote::ToTokens;
use syn::File;
use syn::Item;
use syn::Stmt;
use syn::parse_quote;
use thiserror::Error;

pub struct SimpleFakePathLookup {
    base_path: Path,
    file: File,
}

impl SimpleFakePathLookup {
    #[must_use]
    pub fn new(base_path: Path, contents: &str) -> Self {
        let file = syn::parse_file(contents).unwrap();
        Self { base_path, file }
    }
}

#[derive(Debug, Error)]
pub enum SimpleFakePathLookupError {
    #[error("Unknown path `{}`, expected something starting with `{}`", .path.to_token_stream(), .base_path.to_token_stream())]
    InvalidPrefix { path: Path, base_path: Path },
    #[error("No item exists under {} (#{path_ordinal})", .path.to_token_stream())]
    ItemDidNotExist { path: Path, path_ordinal: usize },
    #[error("{0}")]
    Custom(String),
}

impl PathLookup for SimpleFakePathLookup {
    type Error = SimpleFakePathLookupError;

    fn item_at_path(
        &mut self,
        mut path: Path,
        path_ordinal: usize,
    ) -> Result<(&mut Item, AdditionalItemInfo), Self::Error> {
        if !path.starts_with(&self.base_path) {
            return Err(SimpleFakePathLookupError::InvalidPrefix { path, base_path: self.base_path.clone() });
        }

        path = path.strip_prefix(&self.base_path);

        let (item, parent_ordinal) =
            item_for_path_within_file(path.clone(), path_ordinal, &mut self.file)
                .ok_or(SimpleFakePathLookupError::ItemDidNotExist { path: path.clone(), path_ordinal })?;

        Ok((
            item,
            AdditionalItemInfo {
                parent_path: self
                    .base_path
                    .clone()
                    .concat(path.parent().expect("path was non-empty")),
                parent_path_ordinal: parent_ordinal,
            },
        ))
    }

    fn children_items_at_path(
        &mut self,
        mut path: Path,
        path_ordinal: usize,
    ) -> Result<impl Iterator<Item = &mut Item>, Self::Error> {
        if !path.starts_with(&self.base_path) {
            return Err(SimpleFakePathLookupError::InvalidPrefix { path, base_path: self.base_path.clone() });
        }

        path = path.strip_prefix(&self.base_path);

        if path.is_empty() {
            Ok(iter_children_mut(Either::Right(&mut self.file)))
        } else {
            let (item, _) = item_for_path_within_file(path.clone(), path_ordinal, &mut self.file)
                .ok_or(SimpleFakePathLookupError::ItemDidNotExist { path: path, path_ordinal })?;
            Ok(iter_children_mut(Either::Left(item)))
        }
    }

    fn insert_item_at_path(
        &mut self,
        mut path: Path,
        path_ordinal: usize,
        item: Item,
    ) -> Result<(), Self::Error> {
        if !path.starts_with(&self.base_path) {
            return Err(SimpleFakePathLookupError::InvalidPrefix { path, base_path: self.base_path.clone() });
        }

        path = path.strip_prefix(&self.base_path);

        if path.is_empty() {
            self.file.items.push(item);
        } else {
            let (parent, _) = item_for_path_within_file(path.clone(), path_ordinal, &mut self.file)
                .ok_or(SimpleFakePathLookupError::ItemDidNotExist { path, path_ordinal })?;
            match parent {
                Item::Mod(item_mod) => {
                    if let Some(content) = &mut item_mod.content {
                        content.1.push(item);
                    }
                }
                Item::Fn(item_fn) => item_fn.block.stmts.insert(0, Stmt::Item(item)),
                _ => todo!(),
            }
        }
        Ok(())
    }

    fn save_files(&mut self) -> Result<(), Self::Error> {
        println!("{}", prettyplease::unparse(&self.file));
        Ok(())
    }

    fn custom_err(msg: impl std::fmt::Display) -> Self::Error {
        SimpleFakePathLookupError::Custom(msg.to_string())
    }
}

fn run_file(file: syn::File, expected_stdout: &str) {
    let filename = format!("mixin-core-test-{}", BASE64_URL_SAFE_NO_PAD.encode(&rand::random_iter::<u8>().take(12).collect::<Vec<_>>()));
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
    if !output.status.success() {
        panic!("Mixin Unsuccessful:\nstdout:\n{stdout}\n\nstderr:\n{stderr}");
    }
    assert_eq!(stdout, expected_stdout);
}

pub fn try_apply_mixin(mixins: &str, src: &str, expected_output: &str) {
    let file = syn::parse_file(mixins).unwrap();
    let source_file = SimpleFakePathLookup::new(parse_quote!(dep), src);
    let mixin_file = ParsedMixinFile::parse_from_file(file).unwrap();
    let file = mixin_file.apply(source_file).unwrap().file;
    run_file(file, expected_output);
}
