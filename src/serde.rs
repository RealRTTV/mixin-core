use std::{fmt::Display, iter::Peekable};

use proc_macro2::{TokenStream, TokenTree};
use serde::{Deserializer, de::Visitor};
use thiserror::Error;

struct DeserializableTokenStream(Peekable<std::vec::IntoIter<proc_macro2::TokenTree>>);

impl From<TokenStream> for DeserializableTokenStream {
    fn from(value: TokenStream) -> Self {
        Self(value.into_iter().collect::<Vec<proc_macro2::TokenTree>>().into_iter().peekable())
    }
}

#[derive(Debug, Error)]
pub enum SerdeTokenStreamError {
    #[error("{0}")]
    Custom(String),
    #[error("EOF when a bool was expected.")]
    ExpectedBool,
    #[error("EOF when an int was expected.")]
    ExpectedInt,
}

impl serde::de::Error for SerdeTokenStreamError {
    fn custom<T>(msg: T) -> Self where T: Display {
        Self::Custom(msg.to_string())
    }
}

impl<'de> Deserializer<'de> for DeserializableTokenStream {
    type Error = SerdeTokenStreamError;

    fn deserialize_any<V>(mut self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_bool<V>(mut self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        let TokenTree::Ident(ident) = self.0.next().ok_or(SerdeTokenStreamError::ExpectedBool)? else { return Err(SerdeTokenStreamError::ExpectedBool) };
        if ident == "false" {
            visitor.visit_bool(false)
        } else if ident == "true" {
            visitor.visit_bool(true)
        } else {
            Err(SerdeTokenStreamError::ExpectedBool)
        }
    }

    fn deserialize_i8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        let TokenTree::Literal(lit) = self.0.next().ok_or(SerdeTokenStreamError::ExpectedBool)? else { return Err(SerdeTokenStreamError::ExpectedBool) };
        let val = 
        if ident == "false" {
            visitor.visit_bool(false)
        } else if ident == "true" {
            visitor.visit_bool(true)
        } else {
            Err(SerdeTokenStreamError::ExpectedBool)
        }
    }

    fn deserialize_i16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_i32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_i64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_u8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_u16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_u32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_u64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_f32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_f64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_char<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_str<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_string<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_bytes<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_byte_buf<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_unit<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_unit_struct<V>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_newtype_struct<V>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_tuple<V>(self, len: usize, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_tuple_struct<V>(
        self,
        name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_map<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_struct<V>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_enum<V>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_identifier<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }

    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        todo!()
    }
}

pub fn deserialize_one_or_more_paths<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<syn::Path>, D::Error> {
    struct OneOrMoreVisitor;

    impl<'de2> Visitor<'de2> for OneOrMoreVisitor {
        type Value = Vec<syn::Path>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("A list of strings or a string")
        }

        fn visit_str<E>(self, v: &'_ str) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(vec![
                syn::parse_str::<syn::Path>(v).map_err(serde::de::Error::custom)?,
            ])
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: serde::de::SeqAccess<'de2>,
        {
            let mut vec = vec![];
            while let Some(v) = seq.next_element::<String>()? {
                vec.push(syn::parse_str::<syn::Path>(&v).map_err(serde::de::Error::custom)?);
            }
            Ok(vec)
        }
    }

    deserializer.deserialize_any(OneOrMoreVisitor)
}

pub fn deserialize_one_path<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<syn::Path, D::Error> {
    struct OneVisitor;

    impl<'de2> Visitor<'de2> for OneVisitor {
        type Value = syn::Path;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("A list of strings or a string")
        }

        fn visit_str<E>(self, v: &'_ str) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(syn::parse_str::<syn::Path>(v).map_err(serde::de::Error::custom)?)
        }
    }

    deserializer.deserialize_any(OneVisitor)
}
