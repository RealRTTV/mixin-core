use core::marker::PhantomData;

use proc_macro2::TokenStream;
use serde::Deserialize;
use serde::Deserializer;
use serde::de::DeserializeOwned;
use serde::de::Error;
use serde::de::Visitor;

pub fn from_tokens<T: DeserializeOwned>(
    tokens: impl Into<TokenStream>,
) -> Result<T, toml::de::Error> {
    let tokens = tokens.into();
    toml::de::ValueDeserializer::parse(&format!("{{ {tokens} }}")).and_then(T::deserialize)
}

pub fn deserialize_one_or_more_syn<'de, D: Deserializer<'de>, T: syn::parse::Parse>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    struct OneOrMoreVisitor<T: syn::parse::Parse>(PhantomData<T>);

    impl<'de2, T: syn::parse::Parse> Visitor<'de2> for OneOrMoreVisitor<T> {
        type Value = Vec<T>;

        fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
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
    syn::parse_str::<T>(&String::deserialize(deserializer)?).map_err(Error::custom)
}
