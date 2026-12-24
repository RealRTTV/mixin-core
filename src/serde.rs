use std::{fmt::Display, iter::Peekable};

use proc_macro2::{Delimiter, TokenTree};
use serde::{Deserializer, de::{EnumAccess, Error, MapAccess, SeqAccess, Visitor}};
use syn::Lit;
use thiserror::Error;

pub struct DeserializableTokenStream(Peekable<std::vec::IntoIter<proc_macro2::TokenTree>>);

impl<I: IntoIterator<Item=TokenTree>> From<I> for DeserializableTokenStream {
    fn from(value: I) -> Self {
        Self(value.into_iter().collect::<Vec<proc_macro2::TokenTree>>().into_iter().peekable())
    }
}

#[derive(Debug, Error)]
pub enum SerdeTokenStreamError {
    #[error("{0}")]
    Custom(String),

    #[error("End of file.")]
    EOF,
    #[error(transparent)]
    Invalid(syn::Error),

    #[error("EOF when a bool was expected.")]
    BoolEOF,
    #[error(transparent)]
    InvalidBool(syn::Error),

    #[error("EOF when an int was expected.")]
    IntEOF,
    #[error(transparent)]
    InvalidInt(syn::Error),

    #[error("EOF when a float was expected.")]
    FloatEOF,
    #[error(transparent)]
    InvalidFloat(syn::Error),

    #[error("EOF when a char was expected.")]
    CharEOF,
    #[error(transparent)]
    InvalidChar(syn::Error),

    #[error("EOF when a string was expected.")]
    StringEOF,
    #[error(transparent)]
    InvalidString(syn::Error),

    #[error("EOF when a byte-string was expected.")]
    ByteStringEOF,
    #[error(transparent)]
    InvalidByteString(syn::Error),

    #[error("EOF when an ident was expected.")]
    IdentEOF,

    #[error("EOF when an array was expected.")]
    ArrayEOF,
    #[error(transparent)]
    InvalidArray(syn::Error),

    #[error("EOF when a map was expected.")]
    MapEOF,
    #[error(transparent)]
    InvalidMap(syn::Error),

    #[error("EOF when an enum was expected.")]
    EnumEOF,
    #[error(transparent)]
    InvalidEnum(syn::Error),

    #[error("EOF when a `,` was expected.")]
    CommaSeparatorEOF,
    #[error(transparent)]
    InvalidCommaSeparator(syn::Error),

    #[error("EOF when a `=` was expected.")]
    EqualsSeparatorEOF,
    #[error(transparent)]
    InvalidEqualsSeparator(syn::Error),
}

impl SerdeTokenStreamError {
    #[must_use]
    pub const fn is_eof_error(&self) -> bool {
        use SerdeTokenStreamError as S;
        
        matches!(self, S::EOF | S::BoolEOF | S::IntEOF | S::FloatEOF | S::CharEOF | S::StringEOF | S::ByteStringEOF | S::IdentEOF | S::ArrayEOF | S::MapEOF | S::EnumEOF | S::CommaSeparatorEOF | S::EqualsSeparatorEOF)
    }
}

macro_rules! deserialize_int {
    ($deserialize_fn:ident $suffix:literal $visit_fn:ident) => {
        fn $deserialize_fn<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: Visitor<'de> {
            let tt = self.0.next().ok_or(SerdeTokenStreamError::IntEOF)?;
            let span = tt.span();
            let lit = if let TokenTree::Literal(lit) = tt && let Lit::Int(lit) = Lit::new(lit) {
                lit
            } else {
                return Err(SerdeTokenStreamError::InvalidInt(syn::Error::new(span, "Expected an integer")))
            };
            
            if lit.suffix().ends_with($suffix) || lit.suffix().is_empty() {
                let val = lit.base10_parse().map_err(SerdeTokenStreamError::InvalidInt)?;
                visitor.$visit_fn(val)
            } else {
                Err(SerdeTokenStreamError::InvalidInt(syn::Error::new(span, concat!("Invalid integer suffix, expected `` or `", $suffix, "`"))))
            }
        }
    };
}

macro_rules! deserialize_float {
    ($deserialize_fn:ident $suffix:literal $visit_fn:ident) => {
        fn $deserialize_fn<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: Visitor<'de> {
            let tt = self.0.next().ok_or(SerdeTokenStreamError::FloatEOF)?;
            let span = tt.span();
            let lit = if let TokenTree::Literal(lit) = tt && let Lit::Float(lit) = Lit::new(lit) {
                lit
            } else {
                return Err(SerdeTokenStreamError::InvalidFloat(syn::Error::new(span, "Expected a float")))
            };
            if lit.suffix().ends_with($suffix) || lit.suffix().is_empty() {
                let val = lit.base10_parse().map_err(SerdeTokenStreamError::InvalidFloat)?;
                visitor.$visit_fn(val)
            } else {
                Err(SerdeTokenStreamError::InvalidFloat(syn::Error::new(span, concat!("Invalid float suffix, expected `` or `", $suffix, "`"))))
            }
        }
    };
}

impl serde::de::Error for SerdeTokenStreamError {
    fn custom<T>(msg: T) -> Self where T: Display {
        Self::Custom(msg.to_string())
    }
}

impl<'de> Deserializer<'de> for &'_ mut DeserializableTokenStream {
    type Error = SerdeTokenStreamError;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        match self.0.peek().ok_or(SerdeTokenStreamError::EOF)? {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => self.deserialize_map(visitor),
            TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket => self.deserialize_seq(visitor),
            TokenTree::Ident(ident) if ident == "true" || ident == "false" => self.deserialize_bool(visitor),
            TokenTree::Literal(lit) => match Lit::new(lit.clone()) {
                Lit::Str(_) => self.deserialize_string(visitor),
                Lit::ByteStr(_) => self.deserialize_byte_buf(visitor),
                Lit::Char(_) => self.deserialize_char(visitor),
                Lit::Int(int) => {
                    if !int.suffix().is_empty() {
                        match int.suffix().trim_start_matches("_") {
                            "i8" => self.deserialize_i8(visitor),
                            "i16" => self.deserialize_i16(visitor),
                            "i16" => self.deserialize_i32(visitor),
                            "i64" => self.deserialize_i64(visitor),
                            "u8" => self.deserialize_u8(visitor),
                            "u16" => self.deserialize_u16(visitor),
                            "u16" => self.deserialize_u32(visitor),
                            "u64" => self.deserialize_u64(visitor),
                            _ => Err(SerdeTokenStreamError::InvalidInt(syn::Error::new(lit.span(), "unknown suffix"))),
                        }
                    } else {
                        if int.base10_parse::<u8>().is_ok() {
                            self.deserialize_u8(visitor)
                        } else if int.base10_parse::<u16>().is_ok() {
                            self.deserialize_u16(visitor)
                        } else if int.base10_parse::<u32>().is_ok() {
                            self.deserialize_u32(visitor)
                        } else if int.base10_parse::<u64>().is_ok() {
                            self.deserialize_u64(visitor)
                        } else if int.base10_parse::<i8>().is_ok() {
                            self.deserialize_i8(visitor)
                        } else if int.base10_parse::<i16>().is_ok() {
                            self.deserialize_i16(visitor)
                        } else if int.base10_parse::<i32>().is_ok() {
                            self.deserialize_i32(visitor)
                        } else if int.base10_parse::<i64>().is_ok() {
                            self.deserialize_i64(visitor)
                        } else {
                            Err(SerdeTokenStreamError::InvalidInt(syn::Error::new(lit.span(), "unknown number")))
                        }
                    }
                },
                Lit::Float(float) => {
                    if !float.suffix().is_empty() {
                        match float.suffix().trim_start_matches("_") {
                            "f32" => self.deserialize_f32(visitor),
                            "f64" => self.deserialize_f32(visitor),
                            _ => Err(SerdeTokenStreamError::InvalidFloat(syn::Error::new(lit.span(), "unknown suffix"))),
                        }
                    } else {
                        let f32 = float.base10_parse::<f32>().map_err(SerdeTokenStreamError::InvalidFloat)?;
                        let f64 = float.base10_parse::<f64>().map_err(SerdeTokenStreamError::InvalidFloat)?;
                        if (f32 as f64).to_bits() == f64.to_bits() {
                            self.deserialize_f32(visitor)
                        } else {
                            self.deserialize_f64(visitor)
                        }
                    }
                },
                _ => Err(SerdeTokenStreamError::Invalid(syn::Error::new(lit.span(), "unknown"))),
            },
            tt => Err(SerdeTokenStreamError::Invalid(syn::Error::new(tt.span(), "unknown")))
        }
    }

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        let TokenTree::Ident(ident) = self.0.next().ok_or(SerdeTokenStreamError::BoolEOF)? else { return Err(SerdeTokenStreamError::BoolEOF) };
        if ident == "false" {
            visitor.visit_bool(false)
        } else if ident == "true" {
            visitor.visit_bool(true)
        } else {
            Err(SerdeTokenStreamError::InvalidBool(syn::Error::new(ident.span(), "expected `true` or `false`.")))
        }
    }

    deserialize_int!(deserialize_i8   "i8" visit_i8);
    deserialize_int!(deserialize_i16 "i16" visit_i16);
    deserialize_int!(deserialize_i32 "i32" visit_i32);
    deserialize_int!(deserialize_i64 "i64" visit_i64);
    deserialize_int!(deserialize_u8   "u8" visit_u8);
    deserialize_int!(deserialize_u16 "u16" visit_u16);
    deserialize_int!(deserialize_u32 "u32" visit_u32);
    deserialize_int!(deserialize_u64 "u64" visit_u64);

    deserialize_float!(deserialize_f32 "f32" visit_f32);
    deserialize_float!(deserialize_f64 "f64" visit_f64);

    fn deserialize_char<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        let Some(TokenTree::Literal(lit)) = self.0.next() else { return Err(SerdeTokenStreamError::CharEOF) };
        let span = lit.span();
        let Lit::Char(lit) = Lit::new(lit) else { return Err(SerdeTokenStreamError::InvalidChar(syn::Error::new(span, "Expected a char"))) };
        visitor.visit_char(lit.value())
    }

    fn deserialize_str<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        self.deserialize_string(visitor)
    }

    fn deserialize_string<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        let Some(TokenTree::Literal(lit)) = self.0.next() else { return Err(SerdeTokenStreamError::StringEOF) };
        let span = lit.span();
        let Lit::Str(lit) = Lit::new(lit) else { return Err(SerdeTokenStreamError::InvalidString(syn::Error::new(span, "Expected a string"))) };
        visitor.visit_string(lit.value())
    }

    fn deserialize_bytes<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        self.deserialize_byte_buf(visitor)
    }

    fn deserialize_byte_buf<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        let Some(TokenTree::Literal(lit)) = self.0.next() else { return Err(SerdeTokenStreamError::ByteStringEOF) };
        let span = lit.span();
        let Lit::ByteStr(lit) = Lit::new(lit) else { return Err(SerdeTokenStreamError::InvalidByteString(syn::Error::new(span, "Expected a byte-string"))) };
        visitor.visit_byte_buf(lit.value())
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        visitor.visit_some(self)
    }

    fn deserialize_unit<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        visitor.visit_unit()
    }

    fn deserialize_unit_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        self.deserialize_unit(visitor)
    }

    fn deserialize_newtype_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        let Some(TokenTree::Group(group)) = self.0.next() else { return Err(SerdeTokenStreamError::ArrayEOF) };
        let delim_span = group.delim_span();
        if group.delimiter() != Delimiter::Bracket {
            return Err(SerdeTokenStreamError::InvalidArray(syn::Error::new(delim_span.open(), "Expected `[`")));
        }

        let inner: DeserializableTokenStream = group.stream().into();

        struct Seq {
            inner: DeserializableTokenStream,
            first: bool,
        }

        impl<'a> SeqAccess<'a> for Seq {
            type Error = SerdeTokenStreamError;

            fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>
            where
                T: serde::de::DeserializeSeed<'a> {
                if !core::mem::replace(&mut self.first, false) {
                    let Some(tt) = self.inner.0.next() else { return Ok(None) };
                    let span = tt.span();
                    if let TokenTree::Punct(punct) = tt && punct.as_char() == ',' {
                        // good
                    } else {
                        return Err(SerdeTokenStreamError::InvalidCommaSeparator(syn::Error::new(span, "Expected a comma separator")))
                    }
                }
                
                seed.deserialize(&mut self.inner).map(Some)
            }
        }
        
        visitor.visit_seq(Seq { inner, first: true }).map_err(|e| {
            if e.is_eof_error() {
                SerdeTokenStreamError::InvalidArray(syn::Error::new(delim_span.close(), e))
            } else {
                e
            }
        })
    }

    fn deserialize_tuple<V>(self, _len: usize, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V>(
        self,
        _name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        self.deserialize_tuple(len, visitor)
    }

    fn deserialize_map<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        let Some(TokenTree::Group(group)) = self.0.next() else { return Err(SerdeTokenStreamError::MapEOF) };
        let delim_span = group.delim_span();
        if group.delimiter() != Delimiter::Brace {
            return Err(SerdeTokenStreamError::InvalidMap(syn::Error::new(delim_span.open(), "Expected `[`")));
        }

        let inner: DeserializableTokenStream = group.stream().into();

        struct Map {
            inner: DeserializableTokenStream,
            first: bool,
        }

        impl<'a> MapAccess<'a> for Map {
            type Error = SerdeTokenStreamError;

            fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Self::Error>
            where
                K: serde::de::DeserializeSeed<'a> {
                if self.inner.0.peek().is_none() {
                    return Ok(None)
                }
                if !core::mem::replace(&mut self.first, false) {
                    let Some(tt) = self.inner.0.next() else { return Ok(None) };
                    let span = tt.span();
                    if let TokenTree::Punct(punct) = tt && punct.as_char() == ',' {
                        // good
                    } else {
                        return Err(SerdeTokenStreamError::InvalidCommaSeparator(syn::Error::new(span, "Expected a comma separator")))
                    }
                }
                
                seed.deserialize(MapKey(&mut self.inner)).map(Some)
            }

            fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Self::Error>
            where
                V: serde::de::DeserializeSeed<'a> {
                let tt = self.inner.0.next().ok_or(SerdeTokenStreamError::EqualsSeparatorEOF)?;
                let span = tt.span();
                if let TokenTree::Punct(punct) = tt && punct.as_char() == '=' {
                    // good
                } else {
                    return Err(SerdeTokenStreamError::InvalidEqualsSeparator(syn::Error::new(span, "Expected an equals separator")))
                }

                seed.deserialize(&mut self.inner)
            }
        }
        
        visitor.visit_map(Map { inner, first: true }).map_err(|e| {
            if e.is_eof_error() {
                SerdeTokenStreamError::InvalidMap(syn::Error::new(delim_span.close(), e))
            } else {
                e
            }
        })
    }

    fn deserialize_struct<V>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        self.deserialize_map(visitor)
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        // case `{ ... }`
        struct VariantAccess(DeserializableTokenStream);

        impl<'a> serde::de::VariantAccess<'a> for VariantAccess {
            type Error = SerdeTokenStreamError;

            fn unit_variant(self) -> Result<(), Self::Error> {
                Ok(())
            }

            fn newtype_variant_seed<T>(mut self, seed: T) -> Result<T::Value, Self::Error>
            where
                T: serde::de::DeserializeSeed<'a> {
                seed.deserialize(&mut self.0)
            }

            fn tuple_variant<V>(mut self, _len: usize, visitor: V) -> Result<V::Value, Self::Error>
            where
                V: Visitor<'a> {
                self.0.deserialize_seq(visitor)
            }

            fn struct_variant<V>(
                mut self,
                _fields: &'static [&'static str],
                visitor: V,
            ) -> Result<V::Value, Self::Error>
            where
                V: Visitor<'a> {
                self.0.deserialize_map(visitor)
            }
        }

        impl<'a> EnumAccess<'a> for VariantAccess {
            type Error = SerdeTokenStreamError;

            type Variant = VariantAccess;

            fn variant_seed<V>(mut self, seed: V) -> Result<(V::Value, Self::Variant), Self::Error>
            where
                V: serde::de::DeserializeSeed<'a> {
                let variant = seed.deserialize(MapKey(&mut self.0))?;
                let tt = self.0.0.next().ok_or(SerdeTokenStreamError::MapEOF)?;
                let span = tt.span();
                if let TokenTree::Punct(punct) = tt && punct.as_char() == '=' {
                    let next = self.0.0.next().ok_or(SerdeTokenStreamError::MapEOF)?;
                    Ok((variant, VariantAccess(vec![next].into())))
                } else {
                    Err(SerdeTokenStreamError::InvalidMap(syn::Error::new(span, "Expected an equals sign and a braced body")))
                }
            }
        }

        // case `"HEAD"`
        struct UnitVariantAccess;

        struct UnitEnumAccess<'a>(&'a mut DeserializableTokenStream);
        
        impl<'a> serde::de::VariantAccess<'a> for UnitVariantAccess {
            type Error = SerdeTokenStreamError;

            fn unit_variant(self) -> Result<(), Self::Error> {
                Ok(())
            }

            fn newtype_variant_seed<T>(self, _seed: T) -> Result<T::Value, Self::Error>
            where
                T: serde::de::DeserializeSeed<'a> {
                Err(SerdeTokenStreamError::invalid_type(serde::de::Unexpected::NewtypeVariant, &"unit variant"))
            }

            fn tuple_variant<V>(self, _len: usize, _visitor: V) -> Result<V::Value, Self::Error>
            where
                V: Visitor<'a> {
                Err(SerdeTokenStreamError::invalid_type(serde::de::Unexpected::TupleVariant, &"unit variant"))
            }

            fn struct_variant<V>(
                self,
                _fields: &'static [&'static str],
                _visitor: V,
            ) -> Result<V::Value, Self::Error>
            where
                V: Visitor<'a> {
                Err(SerdeTokenStreamError::invalid_type(serde::de::Unexpected::StructVariant, &"unit variant"))
            }
        }

        impl<'a> serde::de::EnumAccess<'a> for UnitEnumAccess<'_> {
            type Error = SerdeTokenStreamError;

            type Variant = UnitVariantAccess;

            fn variant_seed<V>(self, seed: V) -> Result<(V::Value, Self::Variant), Self::Error>
            where
                V: serde::de::DeserializeSeed<'a> {
                let variant = seed.deserialize(self.0)?;
                Ok((variant, UnitVariantAccess))
            }
        }

        match self.0.peek() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                let access = VariantAccess(group.stream().into());
                let _ = self.0.next();
                visitor.visit_enum(access)
            },
            Some(TokenTree::Literal(lit)) if let Lit::Str(_) = Lit::new(lit.clone()) => visitor.visit_enum(UnitEnumAccess(self)),
            Some(tt) => Err(SerdeTokenStreamError::InvalidEnum(syn::Error::new(tt.span(), "Expected either a `{` group or string literal for an enum variant"))),
            None => Err(SerdeTokenStreamError::EnumEOF),
        }
    }

    fn deserialize_identifier<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        self.deserialize_string(visitor)
    }

    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de> {
        self.deserialize_any(visitor)
    }
}

pub fn deserialize_one_or_more_paths<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<syn::Path>, D::Error> {
    struct OneOrMoreVisitor;

    impl<'de2> Visitor<'de2> for OneOrMoreVisitor {
        type Value = Vec<syn::Path>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(formatter, "A list of strings representing paths or a string representing a path")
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
            write!(formatter, "a string representing a path")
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

struct MapKey<'a>(&'a mut DeserializableTokenStream);

macro_rules! deserialize_identifier {
    ($function_name:ident) => {
        fn $function_name<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: Visitor<'de> {
            self.deserialize_identifier(visitor)
        }
    };
}

impl<'de> Deserializer<'de> for MapKey<'_> {
    type Error = SerdeTokenStreamError;

    deserialize_identifier!(deserialize_any);
    deserialize_identifier!(deserialize_bool);
    deserialize_identifier!(deserialize_i8);
    deserialize_identifier!(deserialize_i16);
    deserialize_identifier!(deserialize_i32);
    deserialize_identifier!(deserialize_i64);
    deserialize_identifier!(deserialize_u8);
    deserialize_identifier!(deserialize_u16);
    deserialize_identifier!(deserialize_u32);
    deserialize_identifier!(deserialize_u64);
    deserialize_identifier!(deserialize_f32);
    deserialize_identifier!(deserialize_f64);
    deserialize_identifier!(deserialize_char);
    deserialize_identifier!(deserialize_str);
    deserialize_identifier!(deserialize_string);
    deserialize_identifier!(deserialize_bytes);
    deserialize_identifier!(deserialize_byte_buf);
    deserialize_identifier!(deserialize_option);
    deserialize_identifier!(deserialize_unit);
    fn deserialize_unit_struct<V>(self, _name: &'static str, visitor: V) -> Result<V::Value, Self::Error> where V: Visitor<'de> { self.deserialize_identifier(visitor) }
    fn deserialize_newtype_struct<V>(self, _name: &'static str, visitor: V) -> Result<V::Value, Self::Error> where V: Visitor<'de> { self.deserialize_identifier(visitor) }
    deserialize_identifier!(deserialize_seq);
    fn deserialize_tuple<V>(self, _len: usize, visitor: V) -> Result<V::Value, Self::Error> where V: Visitor<'de> { self.deserialize_identifier(visitor) }
    fn deserialize_tuple_struct<V>(self, _name: &'static str, _len: usize, visitor: V) -> Result<V::Value, Self::Error> where V: Visitor<'de> { self.deserialize_identifier(visitor) }
    deserialize_identifier!(deserialize_map);
    fn deserialize_struct<V>(self, _name: &'static str, _fields: &'static [&'static str], visitor: V) -> Result<V::Value, Self::Error> where V: Visitor<'de> { self.deserialize_identifier(visitor) }
    fn deserialize_enum<V>(self, _name: &'static str, _variants: &'static [&'static str], visitor: V) -> Result<V::Value, Self::Error> where V: Visitor<'de> { self.deserialize_identifier(visitor) }
    deserialize_identifier!(deserialize_ignored_any);

    fn deserialize_identifier<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: Visitor<'de> {
        let Some(TokenTree::Ident(ident)) = self.0.0.next() else { return Err(SerdeTokenStreamError::IdentEOF) };
        visitor.visit_string(ident.to_string())
    }
}
