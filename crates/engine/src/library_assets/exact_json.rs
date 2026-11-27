//! Duplicate-safe structural comparison without rounding unknown JSON numbers.
use std::{
    collections::{BTreeMap, VecDeque},
    fmt,
};

use serde::de::{DeserializeSeed, MapAccess, SeqAccess, Visitor};

use super::invalid;
use crate::error::EngineError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ExactValue {
    Null,
    Bool(bool),
    String(String),
    Number {
        negative: bool,
        digits: String,
        exponent: i64,
    },
    Array(Vec<Self>),
    Object(BTreeMap<String, Self>),
}

pub(super) struct ParsedJson {
    pub(super) value: ExactValue,
    fractional_token: bool,
}

impl ParsedJson {
    pub(super) fn has_fractional_token(&self) -> bool {
        self.fractional_token
    }
}

pub(super) fn parse(bytes: &[u8]) -> Result<ParsedJson, EngineError> {
    // serde validates syntax/Unicode and depth; tokens preserve the original
    // decimal value even when serde's numeric visitor receives a rounded f64.
    let (mut numbers, syntax) = number_tokens(bytes, b"0")?;
    let fractional_token = numbers.iter().any(|n| n.contains(['.', 'e', 'E']));
    let mut de = serde_json::Deserializer::from_slice(syntax.as_deref().unwrap_or(bytes));
    let value = ExactSeed {
        numbers: &mut numbers,
    }
    .deserialize(&mut de)?;
    de.end()?;
    if !numbers.is_empty() {
        return Err(invalid("unconsumed numeric token"));
    }
    Ok(ParsedJson {
        value,
        fractional_token,
    })
}

/// A source refresh may change only artwork fields, and only to the current converter's result.
pub(crate) fn footprint_geometry_refresh(
    old: &[u8],
    proposed: &[u8],
    regenerated: &[u8],
) -> Result<bool, EngineError> {
    if parse(proposed)?.value != parse(regenerated)?.value {
        return Ok(false);
    }
    unchanged_outside_fields(
        old,
        proposed,
        &[
            "drawings",
            "courtyard",
            "additional_courtyards",
            "silkscreen",
            "fab",
            "assembly",
            "mechanical",
            "stencil_windows",
            "mask_openings",
            "mounting_holes",
            "pour_keepouts",
        ],
    )
}

pub(crate) fn unchanged_outside_fields(
    old: &[u8],
    new: &[u8],
    fields: &[&str],
) -> Result<bool, EngineError> {
    let (ExactValue::Object(mut before), ExactValue::Object(mut after)) =
        (parse(old)?.value, parse(new)?.value)
    else {
        return Ok(false);
    };
    for &field in fields {
        before.remove(field);
        after.remove(field);
    }
    Ok(before == after)
}

#[cfg(test)]
#[test]
fn refresh_preserves_exact_unknown_numbers_and_rejects_obsolete_artwork() {
    let old = br#"{"extension":0.10000000000000001,"silkscreen":[]}"#;
    let current = br#"{"extension":0.10000000000000001,"silkscreen":[1]}"#;
    let rounded = br#"{"extension":0.1,"silkscreen":[1]}"#;
    assert!(footprint_geometry_refresh(old, current, current).unwrap());
    assert!(!footprint_geometry_refresh(old, rounded, rounded).unwrap());
    assert!(!footprint_geometry_refresh(current, old, current).unwrap());
}

/// For schema admission only. Compare the native deserializations of
/// two distinct JSON types at every otherwise-unrepresentable number.
pub(super) fn shape_probe(bytes: &[u8], textual: bool) -> Result<Vec<u8>, EngineError> {
    number_tokens(bytes, if textual { br#""""# } else { b"0" })?
        .1
        .ok_or_else(|| invalid("invalid JSON payload"))
}

fn number_tokens(
    bytes: &[u8],
    placeholder: &[u8],
) -> Result<(VecDeque<String>, Option<Vec<u8>>), EngineError> {
    let mut result = VecDeque::new();
    let mut syntax = None;
    let (mut quoted, mut escaped, mut i) = (false, false, 0);
    while i < bytes.len() {
        let b = bytes[i];
        if quoted {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                quoted = false;
            }
            i += 1;
        } else if b == b'"' {
            quoted = true;
            i += 1;
        } else if b == b'-' || b.is_ascii_digit() {
            let start = i;
            while i < bytes.len()
                && matches!(bytes[i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
            {
                i += 1;
            }
            let token = std::str::from_utf8(&bytes[start..i])
                .map_err(|_| invalid("invalid numeric token encoding"))?;
            // ExactSeed consumes the original lexeme. Use a numeric placeholder
            // only in the syntax walk when serde cannot visit a finite decimal.
            if (token.len() > 300 || token.contains(['e', 'E']))
                && token.parse::<f64>().is_ok_and(|n| !n.is_finite())
            {
                serde_json::from_str::<&serde_json::value::RawValue>(token)?;
                let normalized = syntax.get_or_insert_with(|| bytes.to_vec());
                normalized[start..i].fill(b' ');
                normalized[start..start + placeholder.len()].copy_from_slice(placeholder);
            }
            result.push_back(token.to_owned());
        } else {
            i += 1;
        }
    }
    Ok((result, syntax))
}

struct ExactSeed<'a> {
    numbers: &'a mut VecDeque<String>,
}

impl<'de> DeserializeSeed<'de> for ExactSeed<'_> {
    type Value = ExactValue;
    fn deserialize<D: serde::Deserializer<'de>>(self, de: D) -> Result<Self::Value, D::Error> {
        de.deserialize_any(self)
    }
}

impl ExactSeed<'_> {
    fn number<E: serde::de::Error>(&mut self) -> Result<ExactValue, E> {
        let raw = self
            .numbers
            .pop_front()
            .ok_or_else(|| E::custom("missing numeric token"))?;
        decimal_value(&raw).map_err(E::custom)
    }
}

impl<'de> Visitor<'de> for ExactSeed<'_> {
    type Value = ExactValue;
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("unambiguous JSON")
    }
    fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(ExactValue::Null)
    }
    fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<Self::Value, E> {
        Ok(ExactValue::Bool(value))
    }
    fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
        Ok(ExactValue::String(value.to_owned()))
    }
    fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Self::Value, E> {
        Ok(ExactValue::String(value))
    }
    fn visit_i64<E: serde::de::Error>(mut self, _: i64) -> Result<Self::Value, E> {
        self.number()
    }
    fn visit_u64<E: serde::de::Error>(mut self, _: u64) -> Result<Self::Value, E> {
        self.number()
    }
    fn visit_f64<E: serde::de::Error>(mut self, _: f64) -> Result<Self::Value, E> {
        self.number()
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = seq.next_element_seed(ExactSeed {
            numbers: &mut *self.numbers,
        })? {
            values.push(value);
        }
        Ok(ExactValue::Array(values))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut fields = BTreeMap::new();
        while let Some(key) = map.next_key::<String>()? {
            if fields.contains_key(&key) {
                return Err(serde::de::Error::custom(format!(
                    "duplicate JSON key {key:?}"
                )));
            }
            let value = map.next_value_seed(ExactSeed {
                numbers: &mut *self.numbers,
            })?;
            fields.insert(key, value);
        }
        Ok(ExactValue::Object(fields))
    }
}

fn decimal_value(raw: &str) -> Result<ExactValue, EngineError> {
    let negative = raw.starts_with('-');
    let unsigned = raw.strip_prefix('-').unwrap_or(raw);
    let mut parts = unsigned.split(['e', 'E']);
    let mantissa = parts
        .next()
        .ok_or_else(|| invalid("missing number mantissa"))?;
    let explicit_exponent = parts
        .next()
        .map(str::parse::<i64>)
        .transpose()
        .map_err(|_| invalid("unsupported numeric exponent"))?
        .unwrap_or(0);
    let fractional = mantissa
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let mut exponent = explicit_exponent
        .checked_sub(
            i64::try_from(fractional).map_err(|_| invalid("numeric fraction is too long"))?,
        )
        .ok_or_else(|| invalid("numeric exponent overflow"))?;
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let mut digits = digits.trim_start_matches('0').to_owned();
    if digits.is_empty() {
        return Ok(ExactValue::Number {
            negative: false,
            digits: "0".into(),
            exponent: 0,
        });
    }
    while digits.ends_with('0') {
        digits.pop();
        exponent = exponent
            .checked_add(1)
            .ok_or_else(|| invalid("numeric exponent overflow"))?;
    }
    Ok(ExactValue::Number {
        negative,
        digits,
        exponent,
    })
}

/// Compare the normalized decimal tokens that are actually stored, including
/// mixed integer and exponent notation, without a binary float conversion.
pub(crate) fn compare_numbers(
    a: &serde_json::Number,
    b: &serde_json::Number,
) -> std::cmp::Ordering {
    compare_decimal_tokens(&a.to_string(), &b.to_string())
        .expect("JSON numbers have valid finite encodings")
}

pub(crate) fn compare_decimal_tokens(a: &str, b: &str) -> Result<std::cmp::Ordering, EngineError> {
    fn magnitude(token: &str) -> Result<(i8, i128, String), EngineError> {
        let ExactValue::Number {
            negative,
            digits,
            exponent,
        } = parse(token.as_bytes())?.value
        else {
            return Err(invalid("expected an exact decimal number"));
        };
        let sign = if digits == "0" {
            0
        } else if negative {
            -1
        } else {
            1
        };
        Ok((sign, i128::from(exponent) + digits.len() as i128, digits))
    }
    let (sa, ea, da) = magnitude(a)?;
    let (sb, eb, db) = magnitude(b)?;
    Ok(sa.cmp(&sb).then_with(|| {
        let order = (ea, da).cmp(&(eb, db));
        if sa < 0 { order.reverse() } else { order }
    }))
}
