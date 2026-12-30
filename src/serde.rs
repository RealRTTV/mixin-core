use std::marker::PhantomData;

use proc_macro2::TokenStream;
use quote::format_ident;
use quote::quote;
use serde::Deserialize;
use serde::Deserializer;
use serde::de::DeserializeOwned;
use serde::de::Visitor;

pub(crate) fn from_tokens<T: DeserializeOwned>(
    tokens: impl Into<TokenStream>,
) -> Result<T, toml::de::Error> {
    let tokens = tokens.into();
    toml::de::ValueDeserializer::parse(&format!("{{ {tokens} }}")).and_then(T::deserialize)
}

pub fn from_tokens_or_inline<T: DeserializeOwned>(
    tokens: impl Into<TokenStream>,
    inline_name: &str,
) -> Result<T, toml::de::Error> {
    let tokens = tokens.into();
    if tokens.clone().into_iter().count() == 1 {
        let inline_name = format_ident!("{inline_name}");
        from_tokens(quote! { #inline_name = #tokens })
    } else {
        from_tokens(tokens)
    }
}

pub(crate) fn deserialize_one_or_more_syn<'de, D: Deserializer<'de>, T: syn::parse::Parse>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    struct OneOrMoreVisitor<T: syn::parse::Parse>(PhantomData<T>);

    impl<'de2, T: syn::parse::Parse> Visitor<'de2> for OneOrMoreVisitor<T> {
        type Value = Vec<T>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(
                formatter,
                "A list of strings representing paths or a string representing a path"
            )
        }

        fn visit_str<E>(self, v: &'_ str) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(vec![
                syn::parse_str::<T>(v).map_err(serde::de::Error::custom)?,
            ])
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: serde::de::SeqAccess<'de2>,
        {
            let mut vec = vec![];
            while let Some(v) = seq.next_element::<String>()? {
                vec.push(syn::parse_str::<T>(&v).map_err(serde::de::Error::custom)?);
            }
            Ok(vec)
        }
    }

    deserializer.deserialize_any(OneOrMoreVisitor::<T>(PhantomData))
}

pub fn deserialize_one_syn<'de, D: Deserializer<'de>, T: syn::parse::Parse>(
    deserializer: D,
) -> Result<T, D::Error> {
    struct OneVisitor<T: syn::parse::Parse>(PhantomData<T>);

    impl<'de2, T: syn::parse::Parse> Visitor<'de2> for OneVisitor<T> {
        type Value = T;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(formatter, "a string representing a path")
        }

        fn visit_str<E>(self, v: &'_ str) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(syn::parse_str::<T>(v).map_err(serde::de::Error::custom)?)
        }
    }

    deserializer.deserialize_string(OneVisitor::<T>(PhantomData))
}

pub fn deserialize_seq_or_singleton<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged, bound = "T: DeserializeOwned")]
    enum Untagged<T: DeserializeOwned> {
        Seq(Vec<T>),
        Singleton(T),
    }

    Ok(match Untagged::deserialize(deserializer)? {
        Untagged::Seq(items) => items,
        Untagged::Singleton(item) => vec![item],
    })
}
