use std::path::PathBuf;
use std::process::Command;

use itertools::Either;
use mixin_core::PathExt;
use mixin_core::TypePathSegment;
use mixin_core::file::ParsedMixinFile;
use mixin_core::{Path, PathSegment};
use mixin_core::path_lookup::PathLookup;
use syn::File;
use syn::Item;
use syn::PathArguments;
use syn::Type;
use syn::TypePath;
use syn::parse_quote;
use base64::prelude::*;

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
                        content.1.push(item)
                    }
                }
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

/// Note: Multiple items can match a segment
pub fn segment_matches_item(segment: &PathSegment, item: &Item) -> bool {
    use Item as I;
    use PathSegment as S;
    use syn::PathSegment as sS;
    use PathArguments as A;

    match item {
        I::Const(x) if let S::Typical(sS { ident, arguments: A::None }) = segment => &x.ident == ident,
        I::Enum(x) if let S::Typical(sS { ident, arguments: A::None }) = segment => &x.ident == ident,
        I::ExternCrate(x) if let S::Typical(sS { ident, arguments: A::None }) = segment => &x.ident == ident,
        I::Mod(x) if let S::Typical(sS { ident, arguments: A::None }) = segment => &x.ident == ident,
        I::Static(x) if let S::Typical(sS { ident, arguments: A::None }) = segment => &x.ident == ident,
        I::Struct(x) if let S::Typical(sS { ident, arguments: _ }) = segment => &x.ident == ident,
        I::Trait(x) if let S::Typical(sS { ident, arguments: A::None }) = segment => &x.ident == ident,
        I::Fn(x) if let S::Typical(sS { ident, arguments: A::None }) = segment => &x.sig.ident == ident,
        I::ForeignMod(_) => false, // *barely* not necessary for #[accessible] :)
        I::Impl(x) => match (x.trait_.as_ref(), segment) {
            (Some((item_trait, _)), S::Type(TypePathSegment { type_: path_type, trait_: Some(path_trait), .. })) => item_trait.ends_with(&path_trait) && &x.self_ty == path_type,
            (None, S::Typical(struct_)) => Type::Path(TypePath { attrs: vec![], qself: None, path: syn::Path { leading_colon: None, segments: std::iter::once(struct_.clone()).collect() } }) == *x.self_ty,
            (None, S::Type(TypePathSegment { type_, as_token: None, .. })) => &x.self_ty == type_,
            _ => false,
        }
        I::Macro(_) => false, // ? consider
        I::TraitAlias(x) if let S::Typical(sS { ident, arguments: A::None }) = segment => &x.ident == ident,
        I::Type(x) if let S::Typical(sS { ident, arguments: A::None }) = segment => &x.ident == ident,
        I::Union(x) if let S::Typical(sS { ident, arguments: A::None }) = segment => &x.ident == ident,
        I::Use(_) => false, // yeah no use path resolution, intentional choice.
        _ => false,
    }
}

pub fn iter_children_mut<'a>(
    item: Either<&'a mut Item, &'a mut File>,
) -> impl Iterator<Item = &'a mut Item> {
    enum Iter<'a> {
        Slice(std::slice::IterMut<'a, Item>),
        Empty,
    }

    impl<'a> Iterator for Iter<'a> {
        type Item = &'a mut Item;

        fn next(&mut self) -> Option<Self::Item> {
            match self {
                Self::Slice(iter) => iter.next(),
                Self::Empty => None,
            }
        }
    }

    match item {
        Either::Left(Item::Fn(_)) => todo!(),
        Either::Left(Item::ForeignMod(_)) => todo!(),
        // Either::Left(Item::Impl(x) )=> Iter::Slice(x.items.iter_mut()), // todo
        Either::Left(Item::Mod(x)) => {
            if let Some(x) = &mut x.content {
                Iter::Slice(x.1.iter_mut())
            } else {
                Iter::Empty
            }
        }
        // Either::Left(Item::Trait(x)) => Iter::Slice(x.items.iter_mut()), // todo
        Either::Right(file) => Iter::Slice(file.items.iter_mut()),
        _ => Iter::Empty,
    }
}

pub fn item_for_path_within_file(path: Path, file: &mut File) -> Option<&mut Item> {
    let segments_owned: Vec<PathSegment> = path.segments.into_iter().collect::<Vec<_>>();
    let (segment, rest) = segments_owned.split_first()?;

    for item in &mut file.items {
        if segment_matches_item(segment, item) {
            if let Some(item) = item_for_path_within_file0(rest, item) {
                return Some(item);
            }
        }
    }

    None
}

pub fn item_for_path_within_file0<'a>(
    path: &[PathSegment],
    item: &'a mut Item,
) -> Option<&'a mut Item> {
    let Some((segment, path)) = path.split_first() else {
        return Some(item);
    };
    for item in iter_children_mut(Either::Left(item)) {
        if segment_matches_item(segment, item) {
            if let Some(item) = item_for_path_within_file0(path, item) {
                return Some(item);
            }
        }
    }
    None
}

macro_rules! filename {
    () => {
        &format!("mixin-core-test-{}", BASE64_STANDARD.encode(format!("{}-{}-{}", file!(), line!(), column!())))
    };
}

fn run_file(file: syn::File, filename: &str, expected_stdout: &str) {
    let file_contents = prettyplease::unparse(&file);
    std::fs::write(format!("/tmp/{filename}.rs"), file_contents).unwrap();
    let output = Command::new("/bin/bash")
        .arg("-c")
        .arg(format!("rustc --edition 2024 /tmp/{filename}.rs -o /tmp/{filename} && /tmp/{filename}"))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        panic!("Mixin Unsuccessful:\nstdout:\n{stdout}\n\nstderr:\n{stderr}");
    }
    assert_eq!(stdout, expected_stdout);
}

fn try_apply_mixin(mixins: &str, src: &str, expected_output: &str) {
    let file = syn::parse_file(mixins).unwrap();
    let source_file = SimpleFakePathLookup::new(parse_quote!(dep), src);
    let mixin_file = match ParsedMixinFile::parse_from_file(file) {
        Ok(x) => x,
        Err(e) => panic!("{e}"),
    };
    let file = mixin_file.apply(source_file).unwrap().file;
    run_file(file, filename!(), expected_output);
}

#[test]
fn inject_at_function_head() {
    try_apply_mixin(r#"
#![mixin(dep)]

#[inject(function = "main", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#, r#"
fn main() {
    println!("Hello, world!");
}
"#,
"Injected!!!\nHello, world!\n");
}

#[test]
fn inject_at_static_method_head() {
    try_apply_mixin(r#"
#![mixin(dep)]

#[inject(function = "Foo::bar", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#, r#"

struct Foo;

impl Foo {
    fn bar() {
        println!("Hello, world!");
    }
}

fn main() {
    Foo::bar();
}
"#,
"Injected!!!\nHello, world!\n");
}
