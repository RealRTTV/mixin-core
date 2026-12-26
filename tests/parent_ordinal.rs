use mixin_core::PathWithOrdinal;
use mixin_core::path_lookup::AdditionalItemInfo;
use mixin_core::serde::from_tokens;
use mixin_core::path_lookup::PathLookup;
use proc_macro2::TokenStream;
use syn::parse_quote;

use crate::path_lookup::SimpleFakePathLookup;

mod path_lookup;

#[test]
fn parent_ordinal() {
    let mut path_lookup = SimpleFakePathLookup::new(parse_quote!(dep), r#"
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
"#);
    
    {
        let path = from_tokens::<PathWithOrdinal>(r#"path = "dep::main::a::b::c", ordinal = 8"#.parse::<TokenStream>().unwrap()).unwrap();
        let exp_parent_path = from_tokens::<PathWithOrdinal>(r#"path = "dep::main::a::b", ordinal = 3"#.parse::<TokenStream>().unwrap()).unwrap();
    
        let (_, AdditionalItemInfo { parent_path }) = path_lookup.item_at_path(path).unwrap();
        println!("{exp_parent_path} vs. {parent_path}");
        assert_eq!(exp_parent_path, parent_path);
    }

    {
        let path = from_tokens::<PathWithOrdinal>(r#"path = "dep::main::a::b::c", ordinal = 0"#.parse::<TokenStream>().unwrap()).unwrap();
        let exp_parent_path = from_tokens::<PathWithOrdinal>(r#"path = "dep::main::a::b", ordinal = 0"#.parse::<TokenStream>().unwrap()).unwrap();
    
        let (_, AdditionalItemInfo { parent_path }) = path_lookup.item_at_path(path).unwrap();
        println!("{exp_parent_path} vs. {parent_path}");
        assert_eq!(exp_parent_path, parent_path);
    }

    {
        let path = from_tokens::<PathWithOrdinal>(r#"path = "dep::main::a::b::c", ordinal = 2"#.parse::<TokenStream>().unwrap()).unwrap();
        let exp_parent_path = from_tokens::<PathWithOrdinal>(r#"path = "dep::main::a::b", ordinal = 0"#.parse::<TokenStream>().unwrap()).unwrap();
    
        let (_, AdditionalItemInfo { parent_path }) = path_lookup.item_at_path(path).unwrap();
        println!("{exp_parent_path} vs. {parent_path}");
        assert_eq!(exp_parent_path, parent_path);
    }
}