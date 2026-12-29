//! The protocol writes mappings and directives as tuples. Tuples are open-ended: readers ignore
//! elements they do not know, so that later TypeScript versions can add some.

use std::fmt;

use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, IgnoredAny, SeqAccess, Visitor},
};

use oxc_span::Span;

use crate::{DirectivePolicy, MappedDirective, SpanFeatures, SpanKind, SpanMapping};

pub fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Option::unwrap_or_default)
}

/// Reads `REQUIRED` numbers and an optional one.
struct TupleVisitor<const REQUIRED: usize>;

impl<'de, const REQUIRED: usize> Visitor<'de> for TupleVisitor<REQUIRED> {
    type Value = ([u32; REQUIRED], Option<u32>);

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "an array of at least {REQUIRED} numbers")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut required = [0; REQUIRED];
        for (index, value) in required.iter_mut().enumerate() {
            *value = seq.next_element()?.ok_or_else(|| A::Error::invalid_length(index, &self))?;
        }
        let optional = seq.next_element::<Option<u32>>()?.flatten();
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok((required, optional))
    }
}

fn span<E: Error>(start: u32, length: u32) -> Result<Span, E> {
    let end = start.checked_add(length).ok_or_else(|| E::custom("span end exceeds u32"))?;
    Ok(Span::new(start, end))
}

impl<'de> Deserialize<'de> for SpanMapping {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let ([virtual_start, virtual_length, original_start, original_length, kind], features) =
            deserializer.deserialize_seq(TupleVisitor::<5>)?;
        Ok(Self {
            virtual_span: span(virtual_start, virtual_length)?,
            original_span: span(original_start, original_length)?,
            kind: match kind {
                0 => SpanKind::Verbatim,
                1 => SpanKind::Atom,
                2 => SpanKind::Alias,
                _ => return Err(D::Error::custom(format!("unknown mapping kind {kind}"))),
            },
            features: match features {
                Some(bits) => SpanFeatures::from_bits(bits)
                    .ok_or_else(|| D::Error::custom(format!("unknown mapping features {bits}")))?,
                None => SpanFeatures::all(),
            },
        })
    }
}

impl Serialize for SpanMapping {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (
            self.virtual_span.start,
            self.virtual_span.size(),
            self.original_span.start,
            self.original_span.size(),
            self.kind as u8,
            self.features.bits(),
        )
            .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for MappedDirective {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let ([original_start, original_length, virtual_start, virtual_end, policy], unused_index) =
            deserializer.deserialize_seq(TupleVisitor::<5>)?;
        if virtual_end < virtual_start {
            return Err(D::Error::custom("directive ends before it starts"));
        }
        Ok(Self {
            original_span: span(original_start, original_length)?,
            virtual_span: Span::new(virtual_start, virtual_end),
            policy: match policy {
                0 => DirectivePolicy::Ignore,
                1 => DirectivePolicy::Expect,
                _ => return Err(D::Error::custom(format!("unknown directive policy {policy}"))),
            },
            unused_index,
        })
    }
}

impl Serialize for MappedDirective {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let tuple = (
            self.original_span.start,
            self.original_span.size(),
            self.virtual_span.start,
            self.virtual_span.end,
            self.policy as u8,
        );
        match self.unused_index {
            Some(index) => {
                (tuple.0, tuple.1, tuple.2, tuple.3, tuple.4, index).serialize(serializer)
            }
            None => tuple.serialize(serializer),
        }
    }
}
