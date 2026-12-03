//! Deserializers for values SimplePay writes in more than one way.

use serde::{Deserialize, Deserializer, de};

/// Reads an identifier SimplePay sends as a number in some responses and as text in others.
pub(crate) fn u64<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Identifier {
        Number(u64),
        Text(String),
    }

    match Identifier::deserialize(deserializer)? {
        Identifier::Number(number) => Ok(number),
        Identifier::Text(text) => text.trim().parse().map_err(de::Error::custom),
    }
}
