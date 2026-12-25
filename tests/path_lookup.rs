use itertools::Either;
use mixin_core::file::ParsedMixinFile;
use mixin_core::path::PathExt;
use mixin_core::path_lookup::PathLookup;
use syn::File;
use syn::Item;
use syn::Path;
use syn::PathArguments;
use syn::PathSegment;
use syn::Type;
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

/// Disclaimer: Multiple items can match a segment
pub fn segment_matches_item(segment: &PathSegment, item: &Item) -> bool {
    match item {
        Item::Const(x) => x.ident == segment.ident && segment.arguments == PathArguments::None,
        Item::Enum(x) => x.ident == segment.ident && segment.arguments == PathArguments::None,
        Item::ExternCrate(x) => {
            x.ident == segment.ident && segment.arguments == PathArguments::None
        }
        Item::Fn(x) => x.sig.ident == segment.ident && segment.arguments == PathArguments::None,
        Item::ForeignMod(_) => false, // *barely* not necessary for #[accessible] :)
        Item::Impl(x) => {
            // nightmare because impls can come in anywhere for a type.
            assert!(x.trait_.is_none(), "Cannot index paths for a trait impl.");
            let Type::Path(path) = x.self_ty.as_ref() else {
                panic!("Cannot index paths for non-path impl blocks.")
            };

            // yes this causes errors in situations like:
            // struct Foo;
            //
            // mod inner {
            //     struct Foo;
            //
            //     impl super::Foo {
            //     }
            // }
            // but these are the non-same-depth impl problems.
            path.path.segments.len() == 1 && path.path.segments.first() == Some(segment)
        }
        Item::Macro(_) => false, // ? consider
        Item::Mod(x) => x.ident == segment.ident && segment.arguments == PathArguments::None,
        Item::Static(x) => x.ident == segment.ident && segment.arguments == PathArguments::None,
        Item::Struct(x) => x.ident == segment.ident && segment.arguments == PathArguments::None,
        Item::Trait(x) => x.ident == segment.ident && segment.arguments == PathArguments::None,
        Item::TraitAlias(x) => x.ident == segment.ident && segment.arguments == PathArguments::None,
        Item::Type(x) => x.ident == segment.ident && segment.arguments == PathArguments::None,
        Item::Union(x) => x.ident == segment.ident && segment.arguments == PathArguments::None,
        Item::Use(_) => false, // yeah no use path resolution, intentional choice.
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
    path: &[syn::PathSegment],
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

#[test]
fn inject_at_head() {
    let file = syn::parse_file(
        r#"
#![mixin(dep)]

#[inject(function = "main", at = "HEAD")]
fn at_head() {
    println!("Injected!!!");
}
"#,
    )
    .unwrap();

    let source_file = SimpleFakePathLookup::new(
        parse_quote!(dep),
        r#"
fn main() {
    println!("Hello, world!");
}
"#,
    );

    let mixin_file = match ParsedMixinFile::parse_from_file(file) {
        Ok(x) => x,
        Err(e) => panic!("{e}"),
    };

    mixin_file.apply(source_file).unwrap();
}
