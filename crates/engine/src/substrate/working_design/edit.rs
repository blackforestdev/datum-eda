//! Existing partition owners for the interactive field, routing and annotation operations.
use super::*;
use serde_json::Value;

enum Partition {
    Manifest(Uuid),
    Board,
    Rules,
    Sheet(Uuid),
}
enum Change<'a> {
    Create(Uuid, &'a Value),
    Set(Uuid, Option<&'a Value>),
    Delete(Uuid, &'a Value),
}

pub(super) struct Edit<'a> {
    partition: Partition,
    change: Change<'a>,
}

impl<'a> Edit<'a> {
    pub(super) fn classify(op: &'a Operation) -> Result<Self, EngineError> {
        use Change::*;
        use Operation::*;
        use Partition::*;
        let (partition, change) = match op {
            SetProjectName { project_id, .. }
            | InitializeProjectDisplayUnits { project_id, .. }
            | SetProjectDisplayUnits { project_id, .. }
            | RemoveProjectDisplayUnits { project_id } => {
                (Manifest(*project_id), Set(*project_id, None))
            }
            SetProjectRules { rules_root_id, .. }
            | CreateProjectRule { rules_root_id, .. }
            | SetProjectRule { rules_root_id, .. }
            | DeleteProjectRule { rules_root_id, .. } => (Rules, Set(*rules_root_id, None)),
            SetSchematicSheetName { sheet_id, .. } => (Sheet(*sheet_id), Set(*sheet_id, None)),
            SetSchematicFieldPresentation(edit) => (Sheet(edit.sheet_id), Set(edit.sheet_id, None)),
            CreateSchematicText {
                sheet_id,
                text_id: id,
                text: value,
            }
            | CreateSchematicDrawing {
                sheet_id,
                drawing_id: id,
                drawing: value,
            } => (Sheet(*sheet_id), Create(*id, value)),
            SetSchematicText {
                sheet_id,
                text_id: id,
                ..
            }
            | SetSchematicDrawing {
                sheet_id,
                drawing_id: id,
                ..
            } => (Sheet(*sheet_id), Set(*id, None)),
            DeleteSchematicText {
                sheet_id,
                text_id: id,
                text: value,
            }
            | DeleteSchematicDrawing {
                sheet_id,
                drawing_id: id,
                drawing: value,
            } => (Sheet(*sheet_id), Delete(*id, value)),
            SetBoardName { board_id, .. }
            | SetBoardOutline { board_id, .. }
            | SetBoardStackup { board_id, .. } => (Board, Set(*board_id, None)),
            CreateBoardZone {
                zone_id: id,
                zone: value,
            }
            | CreateBoardTrack {
                track_id: id,
                track: value,
            }
            | CreateBoardVia {
                via_id: id,
                via: value,
            }
            | CreateBoardText {
                text_id: id,
                text: value,
            }
            | CreateBoardDimension {
                dimension_id: id,
                dimension: value,
            } => (Board, Create(*id, value)),
            SetBoardZone {
                zone_id: id,
                zone: value,
            }
            | SetBoardTrack {
                track_id: id,
                track: value,
            }
            | SetBoardVia {
                via_id: id,
                via: value,
            }
            | SetBoardText {
                text_id: id,
                text: value,
            }
            | SetBoardDimension {
                dimension_id: id,
                dimension: value,
            }
            | SetBoardPad {
                pad_id: id,
                pad: value,
            } => (Board, Set(*id, Some(value))),
            Process {
                operation:
                    super::super::process_operations::ProcessOperation::SetFabricationSettings {
                        board_id,
                        ..
                    },
            } => (Board, Set(*board_id, None)),
            SetFootprintElementOverride { package_id: id, .. }
            | SetBoardPackagePosition { package_id: id, .. }
            | SetBoardPackageRotation { package_id: id, .. } => (Board, Set(*id, None)),
            DeleteBoardZone {
                zone_id: id,
                zone: value,
            }
            | DeleteBoardTrack {
                track_id: id,
                track: value,
            }
            | DeleteBoardVia {
                via_id: id,
                via: value,
            }
            | DeleteBoardText {
                text_id: id,
                text: value,
            }
            | DeleteBoardDimension {
                dimension_id: id,
                dimension: value,
            } => (Board, Delete(*id, value)),
            _ => {
                return Err(EngineError::Operation(
                    "This operation requires the journaled Project workflow".into(),
                ));
            }
        };
        Ok(Self { partition, change })
    }
    pub(super) fn is_manifest(&self) -> bool {
        matches!(self.partition, Partition::Manifest(_))
    }
    pub(super) fn source_id(
        &self,
        model: &DesignModel,
        membership: &mut BTreeMap<Uuid, Option<Uuid>>,
    ) -> Result<Uuid, EngineError> {
        let head = match self.partition {
            Partition::Manifest(id) => model.source_shards.iter().find(|s| {
                s.kind == SourceShardKind::ProjectManifest && id == model.project.project_id
            }),
            Partition::Rules => model
                .source_shards
                .iter()
                .find(|s| s.kind == SourceShardKind::RulesRoot),
            Partition::Board => model
                .source_shards
                .iter()
                .find(|s| s.kind == SourceShardKind::BoardRoot),
            Partition::Sheet(id) => model.objects.get(&id).and_then(|sheet| {
                model.source_shards.iter().find(|s| {
                    s.shard_id == sheet.source_shard_id && s.kind == SourceShardKind::SchematicSheet
                })
            }),
        }
        .ok_or_else(|| EngineError::Operation("Working edit source is missing".into()))?;
        let id = match self.change {
            Change::Create(id, _) | Change::Set(id, _) | Change::Delete(id, _) => id,
        };
        if matches!(self.partition, Partition::Board)
            && let Change::Create(_, value) | Change::Set(_, Some(value)) | Change::Delete(_, value) =
                self.change
            && value
                .get("uuid")
                .and_then(Value::as_str)
                .and_then(|s| Uuid::parse_str(s).ok())
                != Some(id)
        {
            return Err(EngineError::Validation(
                "Board payload UUID differs from its operation target".into(),
            ));
        }
        let current = membership
            .get(&id)
            .copied()
            .unwrap_or_else(|| model.objects.get(&id).map(|o| o.source_shard_id));
        match self.change {
            Change::Create(_, _) if current.is_some() => {
                return Err(EngineError::Operation(format!(
                    "Object {id} already exists"
                )));
            }
            Change::Create(_, _) => {
                membership.insert(id, Some(head.shard_id));
            }
            _ if current != Some(head.shard_id) => {
                return Err(EngineError::NotFound {
                    object_type: "working edit target",
                    uuid: id,
                });
            }
            Change::Delete(_, _) => {
                membership.insert(id, None);
            }
            Change::Set(_, _) => (),
        }
        Ok(head.shard_id)
    }
    pub(super) fn apply(
        &self,
        model: &DesignModel,
        kind: TransactionKind,
        value: &mut Value,
        op: &Operation,
        inverse: &mut Vec<Operation>,
    ) -> Result<(), EngineError> {
        match self.partition {
            Partition::Manifest(_) => {
                if !super::super::project_manifest_journal_ops::inverse_project_manifest_operation(
                    value, op, inverse,
                )? {
                    return Err(EngineError::Operation(
                        "Operation does not belong to the Project manifest".into(),
                    ));
                }
            }
            Partition::Rules => {
                super::super::rules_journal_ops::inverse_rules_operation(value, op, inverse)?;
            }
            Partition::Sheet(_) => {
                if !super::super::schematic_sheet_journal_ops::inverse_schematic_sheet_operation(
                    value, op, inverse,
                )? {
                    return Err(EngineError::Operation(
                        "Operation does not belong to the target Sheet".into(),
                    ));
                }
            }
            Partition::Board => {
                if let Operation::SetBoardName { board_id, .. }
                | Operation::SetBoardOutline { board_id, .. }
                | Operation::SetBoardStackup { board_id, .. } = op
                    && value
                        .get("uuid")
                        .and_then(Value::as_str)
                        .and_then(|id| id.parse::<Uuid>().ok())
                        != Some(*board_id)
                {
                    return Err(EngineError::Validation(
                        "Board header edit targets another object".into(),
                    ));
                }
                if kind == TransactionKind::Normal
                    && let Operation::SetFootprintElementOverride {
                        package_id,
                        element_id,
                        value: Some(delta),
                        ..
                    } = op
                {
                    crate::pool::instance_delta::validate_target(
                        model,
                        value,
                        *package_id,
                        *element_id,
                        delta,
                    )?;
                }
                super::super::board_list_journal_ops::BoardPass::new(value).inverse(op, inverse)?;
                super::super::board_source_profile::validate_native(value)?;
            }
        }
        if let Change::Delete(id, preimage) = self.change {
            let actual = inverse.last().map(Edit::classify).transpose()?;
            if !matches!(actual,Some(Edit {change:Change::Create(created, value),..}) if created == id && value == preimage)
            {
                return Err(EngineError::Operation(
                    "Deleted object differs from its working preimage".into(),
                ));
            }
        }
        Ok(())
    }
}
