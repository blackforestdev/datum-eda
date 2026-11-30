//! SQL-backed sources for the same revision-group builder used by native edits.
use super::*;

pub(crate) trait StagedInventory {
    fn unchanged(&self, asset: VerifiedAsset) -> Result<(), EngineError>;
    fn verified(&self, asset: &VerifiedAsset) -> Result<(), EngineError>;
    fn base(&self, id: Uuid) -> Result<Option<(AssetRevisionRef, AssetKind)>, EngineError>;
    fn load(&self, reference: &AssetRevisionRef) -> Result<VerifiedAsset, EngineError>;
    fn edit(&self, base: &VerifiedAsset) -> Result<Option<Value>, EngineError>;
    /// Checks content collisions even on repeat. Returns true on the first
    /// occurrence of the path in this draft (regardless of installed bytes).
    fn retain(&self, path: &str, content: &LibraryContent) -> Result<bool, EngineError>;
}

#[derive(Clone, Copy)]
pub(super) enum AssetSource<'a> {
    Resident(&'a BTreeMap<AssetRevisionRef, VerifiedAsset>),
    Staged(&'a dyn StagedInventory),
}

pub(super) enum Loaded<'a> {
    Borrowed(&'a VerifiedAsset),
    Owned(Box<VerifiedAsset>),
}

impl std::ops::Deref for Loaded<'_> {
    type Target = VerifiedAsset;
    fn deref(&self) -> &VerifiedAsset {
        match self {
            Self::Borrowed(asset) => asset,
            Self::Owned(asset) => asset,
        }
    }
}

impl<'a> AssetSource<'a> {
    pub(super) fn get(self, reference: &AssetRevisionRef) -> Result<Loaded<'a>, EngineError> {
        match self {
            Self::Resident(assets) => Ok(Loaded::Borrowed(&assets[reference])),
            Self::Staged(source) => Ok(Loaded::Owned(Box::new(source.load(reference)?))),
        }
    }
}

pub(crate) fn revise_staged(
    source: &dyn StagedInventory,
    ordinal_source: OrdinalSource<'_>,
    selected: Uuid,
    roots: &[AssetRevisionRef],
    provenance: &WriteProvenance,
    changed_at: Option<String>,
    limits: LibraryAssetLimits,
) -> Result<Vec<AssetRevisionRef>, EngineError> {
    let mut builder = Builder {
        ordinal_source: Some(ordinal_source),
        context: None,
        assets: AssetSource::Staged(source),
        provenance,
        changed_at,
        metadata: None,
        bases: BTreeMap::new(),
        edits: BTreeMap::new(),
        exact_edits: BTreeMap::new(),
        built: BTreeMap::new(),
        visiting: BTreeSet::new(),
        content: BTreeMap::new(),
        changed: vec![],
        limits,
        raw_used: 0,
        staged_count: 0,
        source_ids: None,
    };
    builder.build(selected, builder.kind(selected)?)?;
    for root in roots {
        builder.build(root.asset_id, builder.kind(root.asset_id)?)?;
    }
    builder.changed.sort();
    Ok(builder.changed)
}
