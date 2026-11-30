//! Frozen current-source migration. Preflight is read-only; staging/cutover are
//! separate guarded writes after trusted finite host admission is configured.
mod adapter_identity;
mod cutover;
mod history;
mod history_job;
#[cfg(test)]
mod history_job_tests;
mod ingest;
mod input;
mod inventory;
mod job;
mod manifest_measure;
mod payload;
mod preflight;
pub(super) mod receipt;
mod sealing;
#[cfg(test)]
mod tests;

pub(super) use cutover::{finish, published_source_coverage};
pub(crate) use inventory::Source;
pub(super) use job::{begin, status};

pub(super) fn step(
    conn: &mut rusqlite::Connection,
    job_id: uuid::Uuid,
    max_items: usize,
    limits: crate::substrate::library_asset_resolver::LibraryAssetLimits,
) -> Result<serde_json::Value, crate::error::EngineError> {
    use crate::substrate::library_asset_operations::refusal;
    if max_items == 0 {
        return Err(refusal(
            "migration checkpoint batch exceeds configured admission",
        ));
    }
    let state = job::status(conn, job_id)?;
    if state["phase"] == "complete" {
        return Ok(state);
    }
    job::verify_adapter(conn)?;
    for _ in 0..max_items.min(limits.files) {
        let phase: String = conn.query_row(
            "SELECT phase FROM migration_job WHERE singleton=1",
            [],
            |r| r.get(0),
        )?;
        match phase.as_str() {
            "history" | "history_headers" | "history_relations" => {
                let (status, next) = match phase.as_str() {
                    "history" => ("pending", "history_headers"),
                    "history_headers" => ("retained", "history_relations"),
                    _ => ("headers", "history_select"),
                };
                if !history_job::next(conn, status, limits)? {
                    conn.execute(
                        "UPDATE migration_job SET phase=?1 WHERE singleton=1",
                        [next],
                    )?;
                }
            }
            "history_select" => {
                let tx =
                    conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                history_job::select_catalog_heads(&tx, limits)?;
                tx.execute(
                    "UPDATE migration_job SET phase='inventory' WHERE singleton=1",
                    [],
                )?;
                tx.commit()?;
            }
            "inventory" => {
                if !ingest::next(conn, limits)? {
                    let tx =
                        conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                    sealing::prepare(&tx)?;
                    tx.execute("UPDATE migration_job SET phase='sealing' WHERE singleton=1 AND phase='inventory'", [])?;
                    tx.commit()?;
                }
            }
            "sealing" => {
                if !sealing::next(conn, limits)? {
                    conn.execute("UPDATE migration_job SET phase='ready' WHERE singleton=1 AND phase='sealing'", [])?;
                }
            }
            "ready" | "complete" => break,
            _ => return Err(refusal("unsupported migration checkpoint phase")),
        }
    }
    job::status(conn, job_id)
}

pub(crate) fn preflight(
    sources: &[Source],
    actor: &str,
    purpose: &str,
) -> Result<preflight::Measurements, crate::error::EngineError> {
    if sources.is_empty() {
        return Err(crate::substrate::library_asset_operations::refusal(
            "choose explicit current library sources",
        ));
    }
    preflight::measure(sources, actor, purpose)
}
