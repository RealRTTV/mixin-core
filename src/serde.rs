use serde::{Deserializer, de::Visitor};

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

    deserializer.deserialize_string(OneVisitor)
}
