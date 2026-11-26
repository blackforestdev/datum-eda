//! Optional dated purchasing observations supplied separately from the engineering library.
use crate::error::EngineError;
use serde::Deserialize;
use std::{collections::BTreeMap, io::Read, path::Path};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    part: Uuid,
    manufacturer: String,
    mpn: String,
    source: String,
    as_of_unix_seconds: i64,
    price: Option<Price>,
    stock: Option<u64>,
    lifecycle: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Price {
    amount: String,
    currency: String,
}

pub(super) fn read(
    path: Option<&Path>,
) -> Result<BTreeMap<(Uuid, String, String), Vec<String>>, EngineError> {
    let mut rows = BTreeMap::<(Uuid, String, String), Vec<String>>::new();
    let Some(path) = path else { return Ok(rows) };
    let limit = crate::substrate::library_asset_resolver::server_policy()?.total_bytes;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(limit.saturating_add(1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(EngineError::Validation(
            "Commercial cache exceeds host admission".into(),
        ));
    }
    let clock = rusqlite::Connection::open_in_memory()?;
    for row in serde_json::from_slice::<Vec<Observation>>(&bytes)? {
        if row.manufacturer.trim().is_empty() || row.mpn.trim().is_empty() {
            return Err(EngineError::Validation(
                "Commercial observations need the quoted manufacturer and MPN".into(),
            ));
        }
        if row.source.trim().is_empty() {
            return Err(EngineError::Validation(
                "A commercial observation needs a source".into(),
            ));
        }
        let date: Option<String> = clock.query_row(
            "SELECT strftime('%Y-%m-%dT%H:%M:%SZ',?1,'unixepoch')",
            [row.as_of_unix_seconds],
            |r| r.get(0),
        )?;
        let date = date.ok_or_else(|| {
            EngineError::Validation(
                "Commercial observation timestamp is outside supported calendar".into(),
            )
        })?;
        let mut fields = Vec::new();
        if let Some(price) = row.price {
            let (whole, fraction) = price
                .amount
                .split_once('.')
                .map_or((price.amount.as_str(), None), |(a, b)| (a, Some(b)));
            let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
            if !digits(whole)
                || fraction.is_some_and(|f| !digits(f))
                || price.currency.len() != 3
                || !price.currency.bytes().all(|c| c.is_ascii_uppercase())
            {
                return Err(EngineError::Validation(
                    "A price needs a nonnegative decimal amount and currency code".into(),
                ));
            }
            fields.push(format!("price {} {}", price.amount, price.currency));
        }
        if let Some(stock) = row.stock {
            fields.push(format!("stock {stock}"))
        }
        if let Some(lifecycle) = row.lifecycle.filter(|v| !v.trim().is_empty()) {
            fields.push(format!("lifecycle {lifecycle}"))
        }
        if fields.is_empty() {
            return Err(EngineError::Validation(
                "Commercial observation has no purchasing facts".into(),
            ));
        }
        rows.entry((row.part, row.manufacturer, row.mpn))
            .or_default()
            .push(format!(
                "{} (source {}, as of {date})",
                fields.join(", "),
                row.source
            ));
    }
    Ok(rows)
}
