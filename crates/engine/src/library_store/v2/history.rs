//! Durable bounded cursor over immutable authoring transactions.
use super::*;
use rusqlite::{OptionalExtension, params};

pub(crate) fn hints(conn: &Connection) -> Result<(Option<String>, Option<String>), EngineError> {
    let (cursor, tip): (i64, i64) =
        conn.query_row("SELECT cursor,tip FROM library_history", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    let get = |position: i64| -> Result<Option<String>, EngineError> {
        Ok(conn
            .query_row(
                "SELECT transaction_uuid FROM library_timeline WHERE position=?1",
                [position],
                |r| r.get(0),
            )
            .optional()?)
    };
    Ok((
        if cursor > 0 { get(cursor)? } else { None },
        if cursor < tip { get(cursor + 1)? } else { None },
    ))
}

pub(crate) fn check_target(conn: &Connection, redo: bool, target: Uuid) -> Result<(), EngineError> {
    let (undo, next) = hints(conn)?;
    let expected = if redo { next } else { undo };
    if expected.as_deref() != Some(target.to_string().as_str()) {
        return Err(refusal(
            "library history target differs from current durable cursor",
        ));
    }
    Ok(())
}

pub(crate) fn advance(conn: &Connection, id: Uuid, request: &Value) -> Result<(), EngineError> {
    let action = request["action"]
        .as_str()
        .ok_or_else(|| refusal("history request lacks typed action"))?;
    match action {
        "undo" | "redo" => {
            let target: Uuid = serde_json::from_value(request["transaction_id"].clone())?;
            let redo = action == "redo";
            check_target(conn, redo, target)?;
            conn.execute(
                if redo {
                    "UPDATE library_history SET cursor=cursor+1"
                } else {
                    "UPDATE library_history SET cursor=cursor-1"
                },
                [],
            )?;
        }
        "import" | "revise" | "create" | "commit_definition" | "coalesce" => {
            let cursor: i64 =
                conn.query_row("SELECT cursor FROM library_history", [], |r| r.get(0))?;
            let next = cursor
                .checked_add(1)
                .ok_or_else(|| refusal("library history cursor exhausted"))?;
            conn.execute("DELETE FROM library_timeline WHERE position>?1", [cursor])?;
            conn.execute(
                "INSERT INTO library_timeline VALUES(?1,?2)",
                params![next, id.to_string()],
            )?;
            conn.execute("UPDATE library_history SET cursor=?1,tip=?1", [next])?;
        }
        _ => return Err(refusal("unsupported retained authoring history operation")),
    }
    Ok(())
}
