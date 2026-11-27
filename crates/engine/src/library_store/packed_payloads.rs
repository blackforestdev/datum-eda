//! Optional encoding of individual engineering payloads in immutable release files.
//! The dictionary order is part of encoding 1. Unknown bytes escape verbatim.
use super::*;
use crate::library_assets::AssetKind;
use crate::substrate::library_asset_resolver::release::LibraryReleaseSnapshot;
use rusqlite::{functions::FunctionFlags, params};
const TOKENS: &[&[u8]] = &[
    b"\"schema_version\":",
    b"\"uuid\":",
    b"\"name\":",
    b"\"position\":",
    b"\"diameter_nm\":",
    b"\"padstack\":",
    b"\"rotation\":",
    b"\"description\":",
    b"\"package\":",
    b"\"pads\":",
    b"\"height_nm\":",
    b"\"width_nm\":",
    b"\"layer\":",
    b"\"shape\":",
    b"\"number\":",
    b"\"x\":",
    b"\"y\":",
    b"\"mounting_technology\":",
    b"\"silkscreen\":",
    b"\"mechanical\":",
    b"\"copper\":",
    b"false",
    b"true",
    b"null",
    b"000000",
];
fn encode(mut input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    while let Some((&first, rest)) = input.split_first() {
        if let Some((i, token)) = TOKENS
            .iter()
            .enumerate()
            .find(|(_, t)| t[0] == first && input.starts_with(t))
        {
            output.extend([255, i as u8 + 1]);
            input = &input[token.len()..];
        } else {
            output.push(first);
            if first == 255 {
                output.push(0)
            }
            input = rest;
        }
    }
    output
}

fn decode(input: &[u8], expected: usize, limit: usize) -> Result<Vec<u8>, EngineError> {
    if expected > limit || input.len() > limit {
        return Err(refusal("Packed library payload exceeds host admission"));
    }
    let walk =
        |accept: &mut dyn FnMut(&[u8]) -> Result<(), EngineError>| -> Result<(), EngineError> {
            let mut input = input.iter();
            while let Some(byte) = input.next() {
                let data = if *byte == 255 {
                    let code = input
                        .next()
                        .ok_or_else(|| refusal("Truncated packed payload escape"))?;
                    if *code == 0 {
                        &[255][..]
                    } else {
                        *TOKENS
                            .get(usize::from(*code) - 1)
                            .ok_or_else(|| refusal("Unknown packed payload token"))?
                    }
                } else {
                    std::slice::from_ref(byte)
                };
                accept(data)?;
            }
            Ok(())
        };
    let mut count = 0usize;
    walk(&mut |data| {
        count = count
            .checked_add(data.len())
            .filter(|n| *n <= expected)
            .ok_or_else(|| refusal("Packed payload exceeds declared length"))?;
        Ok(())
    })?;
    if count != expected {
        return Err(refusal("Packed payload differs from declared length"));
    }
    let mut output = Vec::new();
    output
        .try_reserve_exact(count)
        .map_err(|_| refusal("Packed payload allocation unavailable"))?;
    walk(&mut |data| {
        output.extend_from_slice(data);
        Ok(())
    })?;

    Ok(output)
}

pub(super) fn pack(
    conn: &Connection,
    release: &LibraryReleaseSnapshot,
    kinds: &[AssetKind],
) -> Result<(), EngineError> {
    if kinds.is_empty() {
        return Ok(());
    }
    conn.execute_batch(
        "CREATE TABLE release_packed_payloads(
        digest TEXT PRIMARY KEY REFERENCES content(digest), codec INTEGER NOT NULL CHECK(codec=1),
        logical_bytes INTEGER NOT NULL CHECK(logical_bytes>=0), data BLOB NOT NULL) WITHOUT ROWID;",
    )?;
    let mut seen = std::collections::BTreeSet::new();
    for asset in release
        .assets
        .values()
        .filter(|a| kinds.contains(&a.revision().kind))
    {
        let key = asset.revision().payload_ref.as_str();
        if !seen.insert(key) {
            continue;
        }
        let bytes = asset.payload().raw_bytes();
        let packed = encode(bytes);
        if packed.len() >= bytes.len() {
            continue;
        }
        conn.execute(
            "INSERT INTO release_packed_payloads VALUES(?1,1,?2,?3)",
            params![key, bytes.len() as i64, packed],
        )?;
        conn.execute(
            "UPDATE content SET bytes=X'',byte_length=0 WHERE digest=?1",
            [key],
        )?;
    }
    Ok(())
}

pub(super) fn install_reader(conn: &Connection) -> Result<(), EngineError> {
    let packed:bool=conn.query_row("SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE type='table' AND name='release_packed_payloads')",[],|r|r.get(0))?;
    if !packed {
        return Ok(());
    }
    let role: String = conn.query_row("SELECT role FROM store_metadata", [], |r| r.get(0))?;
    if role != "installed" {
        return Err(refusal(
            "Packed content requires an immutable installed release",
        ));
    }
    let limit = crate::substrate::library_asset_resolver::server_policy()?.blob_bytes;
    conn.create_scalar_function(
        "datum_unpack",
        3,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_INNOCUOUS,
        move |ctx| {
            if ctx.get::<i64>(0)? != 1 {
                return Err(rusqlite::Error::UserFunctionError(
                    "Unsupported release payload encoding".into(),
                ));
            }
            let expected = ctx.get::<usize>(1)?;
            let bytes = ctx.get_raw(2).as_blob()?;
            decode(bytes, expected, limit)
                .map_err(|e| rusqlite::Error::UserFunctionError(e.to_string().into()))
        },
    )?;
    conn.execute_batch(&format!("CREATE TEMP VIEW content AS
        SELECT c.digest,c.media_type,coalesce(p.logical_bytes,c.byte_length) AS byte_length,
          CASE WHEN p.digest IS NULL THEN c.bytes ELSE datum_unpack(p.codec,p.logical_bytes,CASE WHEN length(p.data)<p.logical_bytes AND length(p.data)<={limit} THEN p.data END) END AS bytes
        FROM main.content c LEFT JOIN main.release_packed_payloads p USING(digest);"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhausted_read_budget_refuses_before_decoding() {
        let conn = Connection::open_in_memory().unwrap();
        conn.create_scalar_function(
            "unexpected_decode",
            0,
            FunctionFlags::SQLITE_UTF8,
            |_| -> rusqlite::Result<Vec<u8>> {
                Err(rusqlite::Error::UserFunctionError(
                    "unexpected decompression".into(),
                ))
            },
        )
        .unwrap();
        conn.execute_batch("CREATE TEMP VIEW content AS SELECT 'key' AS digest, 10 AS byte_length, unexpected_decode() AS bytes").unwrap();
        let mut used = 7;
        let error =
            super::super::reader::read(&conn, "content", "key", 20, &mut used, 10).unwrap_err();
        assert!(error.to_string().contains("exceeds host resource policy"));
        assert_eq!(used, 7);
    }
    #[test]
    fn dictionary_round_trip_and_corruption_bound() {
        let input = [b"{\"uuid\":\"abc\",\"x\":1000000}".as_slice(), &[255, 1, 2]].concat();
        let packed = encode(&input);
        assert!(packed.len() < input.len());
        assert_eq!(decode(&packed, input.len(), input.len()).unwrap(), input);
        for invalid in [&[255][..], &[255, 250], &[255, 2, 255, 2]] {
            assert!(decode(invalid, 1, 64).is_err())
        }
        assert!(decode(&packed, input.len(), 1).is_err());
    }
}
