//! Resolve a generation-pinned source selection for the existing Import transaction.
use super::*;
use crate::substrate::library_asset_resolver::{
    LibraryAssetLimits, release::LibraryReleaseSnapshot,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Selection {
    store_id: Uuid,
    expected_generation: u64,
    roots: Vec<AssetRevisionRef>,
}

impl Selection {
    pub(super) fn read(
        &self,
        path: &Path,
        limits: LibraryAssetLimits,
    ) -> Result<LibraryReleaseSnapshot, EngineError> {
        let mut source = open(path, self.store_id, false)?;
        let tx = source.transaction()?;
        if schema_v2::version(&tx)? != 2 {
            return Err(refusal("selected import requires a schema2 source"));
        }
        if generation(&tx)? != self.expected_generation {
            return Err(refusal("selected import source generation changed"));
        }
        if self.roots.is_empty() || self.roots.len() > limits.files {
            return Err(refusal("selected import needs bounded explicit roots"));
        }
        v2::query::verify_heads(&tx)?;
        for root in &self.roots {
            if v2::current(&tx, root.asset_id)?.as_ref() != Some(root) {
                return Err(refusal(
                    "selected import root is not its active source revision",
                ));
            }
        }
        let snapshot = closure::resolve(&tx, &self.roots, limits)?;
        if snapshot.objects.len().saturating_add(snapshot.blobs.len()) > limits.files {
            return Err(refusal("selected import inventory exceeds the file limit"));
        }
        tx.commit()?;
        Ok(snapshot)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{fixture_schema, request};
    use super::*;

    #[test]
    fn selected_import_counts_the_entire_portable_inventory() {
        let source = fixture_schema(2);
        let selection = Selection {
            store_id: source.store,
            expected_generation: 1,
            roots: vec![source.asset.clone()],
        };
        let limits = LibraryAssetLimits {
            files: 3,
            depth: 4,
            metadata_bytes: 100_000,
            blob_bytes: 100_000,
            total_bytes: 1_000_000,
        };
        let snapshot = selection.read(&source.db, limits).unwrap();
        assert_eq!(snapshot.objects.len() + snapshot.blobs.len(), 3);
        let result = selection.read(&source.db, LibraryAssetLimits { files: 2, ..limits });
        assert!(result.err().unwrap().to_string().contains("file limit"));
        let result = selection.read(
            &source.db,
            LibraryAssetLimits {
                metadata_bytes: snapshot.manifest_bytes.len() - 1,
                ..limits
            },
        );
        assert!(result.is_err());
    }

    #[test]
    fn selected_import_retains_exact_payload_and_transaction_replay() {
        let source = fixture_schema(2);
        let destination = fixture_schema(2);
        let mut import = json!({
            "action":"import", "store_id":destination.store, "expected_generation":1,
            "request_id":Uuid::new_v4(), "candidate":source.db,
            "selection":{"store_id":source.store, "expected_generation":0,"roots":[source.asset]}
        });
        assert!(request(&destination.db, import.clone()).is_err());
        import["selection"]["expected_generation"] = json!(1);
        let result = request(&destination.db, import.clone()).unwrap();
        assert_eq!(result["generation"], 2);
        assert_eq!(request(&destination.db, import).unwrap(), result);
        let fetched = request(
            &destination.db,
            json!({
                "action":"get","store_id":destination.store,"asset":source.asset
            }),
        )
        .unwrap();
        assert_eq!(
            fetched["payload_json"].as_str().unwrap().as_bytes(),
            source.payload
        );
        request(
            &destination.db,
            json!({
                "action":"undo","store_id":destination.store,"request_id":Uuid::new_v4(),
                "expected_generation":2,"transaction_id":result["transaction_id"]
            }),
        )
        .unwrap();
        let another = json!({
            "action":"import","store_id":destination.store,"request_id":Uuid::new_v4(),
            "expected_generation":3,"candidate":source.db,
            "selection":{"store_id":source.store,"expected_generation":1,"roots":[source.asset]}
        });
        assert!(
            request(&destination.db, another)
                .unwrap_err()
                .to_string()
                .contains("redo history")
        );
    }
}
