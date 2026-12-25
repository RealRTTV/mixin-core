use std::process::Command;

use base64::prelude::*;
use itertools::Either;
use mixin_core::Path;
use mixin_core::PathExt;
use mixin_core::file::ParsedMixinFile;
use mixin_core::path_lookup::PathLookup;
use mixin_core::path_lookup::item_for_path_within_file;
use mixin_core::path_lookup::iter_children_mut;
use syn::File;
use syn::Item;
use syn::Stmt;
use syn::parse_quote;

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

impl PathLookup for SimpleFakePathLookup {
    type Error = !;

    fn item_at_path(&mut self, path: Path) -> Result<&mut Item, Self::Error> {
        if !path.starts_with(&self.base_path) {
            let base_path = &self.base_path;
            panic!(
                "Unknown path `{}`, expected something starting with `{}`",
                quote::quote!(#path),
                quote::quote!(#base_path)
            );
        }

        let remaining = path.strip_prefix(&self.base_path);
        Ok(item_for_path_within_file(remaining, &mut self.file).expect("Item did not exist"))
    }

    fn children_items_at_path(
        &mut self,
        path: Path,
    ) -> Result<impl Iterator<Item = &mut Item>, Self::Error> {
        if path.is_empty() {
            Ok(iter_children_mut(Either::Right(&mut self.file)))
        } else {
            let parent =
                item_for_path_within_file(path, &mut self.file).expect("Item did not exist");
            Ok(iter_children_mut(Either::Left(parent)))
        }
    }

    fn insert_item_at_path(&mut self, path: Path, item: Item) -> Result<(), Self::Error> {
        if path.is_empty() {
            self.file.items.push(item);
        } else {
            let parent =
                item_for_path_within_file(path, &mut self.file).expect("Item did not exist");
            match parent {
                Item::Mod(item_mod) => {
                    if let Some(content) = &mut item_mod.content {
                        content.1.push(item);
                    }
                },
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
}

macro_rules! filename {
    () => {
        &format!(
            "mixin-core-test-{}",
            BASE64_STANDARD.encode(format!("{}-{}-{}", file!(), line!(), column!()))
        )
    };
}

fn run_file(file: syn::File, filename: &str, expected_stdout: &str) {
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
    let mixin_file = match ParsedMixinFile::parse_from_file(file) {
        Ok(x) => x,
        Err(e) => panic!("{e}"),
    };
    let file = mixin_file.apply(source_file).unwrap().file;
    run_file(file, filename!(), expected_output);
}
