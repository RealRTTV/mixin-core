use mixin_core::at::target_item::Ordinal;
use mixin_core::at::target_item::TargetItem;
use mixin_core::path_lookup::AdditionalItemInfo;
use mixin_core::path_lookup::PathLookup;
use mixin_core::serde::from_tokens;
use proc_macro2::TokenStream;
use syn::parse_quote;

use crate::path_lookup::SimpleFakePathLookup;

mod path_lookup;

#[test]
fn parent_ordinal() {
    let mut path_lookup = SimpleFakePathLookup::new(
        parse_quote!(dep),
        r#"
        fn main() {
            {
                fn a() {
                    {
                        fn b() {
                            {
                                fn c() {}
                            }
                            {
                                fn c() {}
                            }
                            {
                                fn d() {}
                            }
                            {
                                fn c() {}
                            }
                        }
                    }

                    {
                        fn b() {
                            {
                                fn c() {}
                            }
                            {
                                fn c() {}
                            }
                        }
                    }
                }
            }

            {
                fn a() {
                    {
                        fn b() {
                            {
                                fn c() {}
                            }
                            {
                                fn c() {}
                            }
                        }
                    }

                    {
                        fn b() {
                            {
                                fn c() {}
                            }
                            {
                                fn c() {}
                            }
                        }
                    }
                }
            }
        }
"#,
    );

    {
        let path = from_tokens::<TargetItem>(
            r#"path = "dep::main::a::b::c", ordinal = 8"#.parse::<TokenStream>().unwrap(),
        )
        .unwrap();
        let exp_parent_path = from_tokens::<TargetItem>(
            r#"path = "dep::main::a::b", ordinal = 3"#.parse::<TokenStream>().unwrap(),
        )
        .unwrap();

        let (
            _,
            AdditionalItemInfo {
                parent_path,
                parent_path_ordinal,
            },
        ) = path_lookup.item_at_path(path.path, path.ordinal.unwrap_specific()).unwrap();
        let parent_path = TargetItem { path: parent_path, ordinal: Ordinal::Specific(parent_path_ordinal) };
        println!("{exp_parent_path} vs. {parent_path}");
        assert_eq!(exp_parent_path, parent_path);
    }

    {
        let path = from_tokens::<TargetItem>(
            r#"path = "dep::main::a::b::c", ordinal = 0"#.parse::<TokenStream>().unwrap(),
        )
        .unwrap();
        let exp_parent_path = from_tokens::<TargetItem>(
            r#"path = "dep::main::a::b", ordinal = 0"#.parse::<TokenStream>().unwrap(),
        )
        .unwrap();

        let (
            _,
            AdditionalItemInfo {
                parent_path,
                parent_path_ordinal,
            },
        ) = path_lookup.item_at_path(path.path, path.ordinal.unwrap_specific()).unwrap();
        let parent_path = TargetItem { path: parent_path, ordinal: Ordinal::Specific(parent_path_ordinal) };
        println!("{exp_parent_path} vs. {parent_path}");
        assert_eq!(exp_parent_path, parent_path);
    }

    {
        let path = from_tokens::<TargetItem>(
            r#"path = "dep::main::a::b::c", ordinal = 2"#.parse::<TokenStream>().unwrap(),
        )
        .unwrap();
        let exp_parent_path = from_tokens::<TargetItem>(
            r#"path = "dep::main::a::b", ordinal = 0"#.parse::<TokenStream>().unwrap(),
        )
        .unwrap();

        let (
            _,
            AdditionalItemInfo {
                parent_path,
                parent_path_ordinal,
            },
        ) = path_lookup.item_at_path(path.path, path.ordinal.unwrap_specific()).unwrap();
        let parent_path = TargetItem { path: parent_path, ordinal: Ordinal::Specific(parent_path_ordinal) };
        println!("{exp_parent_path} vs. {parent_path}");
        assert_eq!(exp_parent_path, parent_path);
    }
}
