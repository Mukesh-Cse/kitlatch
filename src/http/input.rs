//! Strict JSON mapping. Keep transport-specific constraints out of the comparison.

use std::{fmt, marker::PhantomData};

use serde::{
    Deserialize, Deserializer,
    de::{IntoDeserializer, MapAccess, Visitor, value::MapAccessDeserializer},
};
use serde_json::value::RawValue;

use crate::domain::{Inspection, Reading, Sku, Slot};

// Serde can decode a Rust struct from a positional array. The wire contract
// requires named fields and rejects duplicate keys, including within a read.
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = Object<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON object")
            }

            fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }

        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    recipe: Vec<Object<Entry>>,
    frames: [Vec<Object<Entry>>; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    #[serde(deserialize_with = "slot_string")]
    slot: Slot,
    sku: Sku,
}

// A tagged enum object such as {"A1":null} is not a slot string.
fn slot_string<'de, D: Deserializer<'de>>(d: D) -> Result<Slot, D::Error> {
    Slot::deserialize(String::deserialize(d)?.into_deserializer())
}

fn readings(entries: Vec<Object<Entry>>) -> Vec<Reading> {
    entries
        .into_iter()
        .map(|Object(Entry { slot, sku })| Reading { slot, sku })
        .collect()
}

pub(super) fn parse(raw: &RawValue) -> serde_json::Result<Inspection> {
    let Object(payload): Object<Payload> = serde_json::from_str(raw.get())?;
    Ok(Inspection {
        recipe: readings(payload.recipe),
        frames: payload.frames.map(readings),
    })
}
