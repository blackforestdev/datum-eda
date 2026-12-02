//! Project fabrication settings backed by the board source. Preserve raw field
//! presence so Undo also restores projects created before these settings existed.
use super::{EngineError, Value, refusal};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

const SETUP: &str = "pad_expansion_setup";
const MASK: &str = "pad_to_mask_clearance_nm";
const PASTE: &str = "pad_to_paste_clearance_nm";
const WEB: &str = "solder_mask_min_width_nm";
const RATIO: &str = "pad_to_paste_ratio_ppm";
const FOIL: &str = "stencil_thickness_nm";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FabricationSettings {
    pub mask_nm: i64,
    pub paste_nm: i64,
    pub ratio_ppm: i32,
    pub minimum_web_nm: i64,
    pub thickness_nm: i64,
}

impl FabricationSettings {
    pub const FACTORY: Self = Self {
        mask_nm: 50_000,
        paste_nm: -25_000,
        ratio_ppm: 0,
        minimum_web_nm: 75_000,
        thickness_nm: 120_000,
    };

    pub fn read(board: &Value) -> Result<Self, EngineError> {
        Ok(FabricationFields::read(board)?.effective())
    }

    pub fn validate(self) -> Result<(), EngineError> {
        if self.minimum_web_nm < 0 {
            return Err(refusal("minimum solder mask web cannot be negative"));
        }
        if self.thickness_nm <= 0 {
            return Err(refusal("stencil thickness must be positive"));
        }
        if self.ratio_ppm <= -1_000_000 {
            return Err(refusal(
                "paste reduction must leave a positive relative aperture dimension",
            ));
        }
        if self.mask_nm.checked_mul(2).is_none() || self.paste_nm.checked_mul(2).is_none() {
            return Err(refusal(
                "per-edge margin exceeds the representable aperture dimension",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarginFields {
    mask_nm: Option<i64>,
    paste_nm: Option<i64>,
    ratio_ppm: Option<i32>,
    minimum_web_nm: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FabricationFields {
    margins: Option<MarginFields>,
    thickness_nm: Option<i64>,
}

fn field<T: DeserializeOwned>(value: &Value, key: &str) -> Result<Option<T>, EngineError> {
    value
        .get(key)
        .map(|v| serde_json::from_value(v.clone()).map_err(Into::into))
        .transpose()
}

impl FabricationFields {
    pub(crate) fn read(board: &Value) -> Result<Self, EngineError> {
        let margins = match board.get(SETUP) {
            Some(value) if value.is_object() => Some(MarginFields {
                mask_nm: field(value, MASK)?,
                paste_nm: field(value, PASTE)?,
                ratio_ppm: field(value, RATIO)?,
                minimum_web_nm: field(value, WEB)?,
            }),
            Some(_) => return Err(refusal("board pad expansion setup must be an object")),
            None => None,
        };
        Ok(Self {
            margins,
            thickness_nm: field(board, FOIL)?,
        })
    }

    fn effective(self) -> FabricationSettings {
        let margins = self.margins.unwrap_or_default();
        FabricationSettings {
            mask_nm: margins.mask_nm.unwrap_or_default(),
            paste_nm: margins.paste_nm.unwrap_or_default(),
            ratio_ppm: margins.ratio_ppm.unwrap_or_default(),
            minimum_web_nm: margins.minimum_web_nm.unwrap_or_default(),
            thickness_nm: self
                .thickness_nm
                .unwrap_or(FabricationSettings::FACTORY.thickness_nm),
        }
    }

    pub(crate) fn updated(mut self, settings: FabricationSettings) -> Result<Self, EngineError> {
        settings.validate()?;
        let old = self.effective();
        if (old.mask_nm, old.paste_nm, old.ratio_ppm)
            != (settings.mask_nm, settings.paste_nm, settings.ratio_ppm)
        {
            self.margins = Some(MarginFields {
                mask_nm: Some(settings.mask_nm),
                paste_nm: Some(settings.paste_nm),
                ratio_ppm: Some(settings.ratio_ppm),
                minimum_web_nm: self.margins.and_then(|m| m.minimum_web_nm),
            });
        }
        if old.minimum_web_nm != settings.minimum_web_nm {
            self.margins
                .get_or_insert_with(Default::default)
                .minimum_web_nm = Some(settings.minimum_web_nm);
        }
        if self.thickness_nm != Some(settings.thickness_nm) {
            self.thickness_nm = Some(settings.thickness_nm);
        }
        Ok(self)
    }

    pub(crate) fn apply(self, board: &mut Value, previous: Self) -> Result<(), EngineError> {
        if Self::read(board)? != previous {
            return Err(refusal("stale board fabrication settings"));
        }
        let root = board
            .as_object_mut()
            .ok_or_else(|| refusal("invalid BoardRoot"))?;
        if let Some(fields) = self.margins {
            let setup = root
                .entry(SETUP)
                .or_insert_with(|| serde_json::json!({}))
                .as_object_mut()
                .ok_or_else(|| refusal("invalid board expansion setup"))?;
            for (key, value) in [
                (MASK, fields.mask_nm),
                (WEB, fields.minimum_web_nm),
                (PASTE, fields.paste_nm),
                (RATIO, fields.ratio_ppm.map(i64::from)),
            ] {
                if let Some(v) = value {
                    setup.insert(key.into(), v.into());
                } else {
                    setup.remove(key);
                }
            }
        } else if let Some(setup) = root.get(SETUP) {
            let keys = setup
                .as_object()
                .ok_or_else(|| refusal("invalid board expansion setup"))?;
            if keys
                .keys()
                .any(|k| ![MASK, PASTE, RATIO, WEB].contains(&k.as_str()))
            {
                return Err(refusal(
                    "removing board expansion setup would remove other fields",
                ));
            }
            root.remove(SETUP);
        }
        if let Some(nm) = self.thickness_nm {
            root.insert(FOIL.into(), nm.into());
        } else {
            root.remove(FOIL);
        }
        Ok(())
    }
}

pub(in crate::substrate) fn validate_batch(
    model: &super::DesignModel,
    batch: &super::OperationBatch,
) -> Result<(), EngineError> {
    use super::{Operation, ProcessOperation, SourceShardKind};
    for op in &batch.operations {
        let Operation::Process {
            operation:
                ProcessOperation::SetFabricationSettings {
                    previous, settings, ..
                },
        } = op
        else {
            continue;
        };
        if previous == settings || previous.updated(settings.effective())? != *settings {
            return Err(refusal("invalid fabrication settings edit"));
        }
        let old = previous.effective();
        let new = settings.effective();
        if (old.mask_nm, old.paste_nm, old.ratio_ppm) == (new.mask_nm, new.paste_nm, new.ratio_ppm)
        {
            continue;
        }
        let before = model.materialized_source_shard_value(SourceShardKind::BoardRoot)?;
        let mut after = before.clone();
        settings.apply(&mut after, *previous)?;
        validate_openings(model, &before, &after)?;
    }
    Ok(())
}

fn validate_openings(
    model: &super::DesignModel,
    before: &Value,
    after: &Value,
) -> Result<(), EngineError> {
    use crate::board::PlacedPackage;
    use crate::substrate::component_pad_source::{
        ComponentPadSource, process::board_display::BoardDisplayOpenings,
    };

    let Some(groups) = after["component_pads"].as_object() else {
        return Ok(());
    };
    let Some(mut proposed) = BoardDisplayOpenings::new(model, after) else {
        return Ok(());
    };
    // Historic boards may omit individual margin keys. Normalize their legacy
    // zero defaults only for this qualification control, so missing keys cannot
    // disguise a collapsed proposed aperture on an otherwise proven pad.
    let mut baseline = std::borrow::Cow::Borrowed(before);
    if [MASK, PASTE, RATIO]
        .iter()
        .any(|key| before[SETUP].get(*key).is_none())
    {
        let setup = &mut baseline.to_mut()[SETUP];
        for key in [MASK, PASTE, RATIO] {
            if setup.get(key).is_none() {
                setup[key] = 0.into();
            }
        }
    }
    let mut current = BoardDisplayOpenings::new(model, &baseline);
    for (package, rows) in groups {
        let Some(raw_pose) = after["packages"].get(package) else {
            continue;
        };
        let pose: PlacedPackage = serde_json::from_value(raw_pose.clone())?;
        for row in rows.as_array().into_iter().flatten() {
            let pad: ComponentPadSource = serde_json::from_value(row.clone())?;
            if let Err(error) = proposed.geometry(&pad, &pose)
                && current
                    .as_mut()
                    .is_some_and(|old| old.geometry(&pad, &pose).is_ok())
            {
                return Err(refusal(&format!(
                    "adjustment would invalidate opening on pad {}: {error}",
                    pad.uuid
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn legacy_raw_absences_and_extensions_restore_exactly() {
        for mut board in [
            json!({}),
            json!({"pad_expansion_setup":{"pad_to_mask_clearance_nm":0,"extension":"preserved"}}),
        ] {
            let original = board.clone();
            let before = FabricationFields::read(&board).unwrap();
            let next = before.updated(FabricationSettings::FACTORY).unwrap();
            next.apply(&mut board, before).unwrap();
            assert_eq!(
                FabricationSettings::read(&board).unwrap(),
                FabricationSettings::FACTORY
            );
            before.apply(&mut board, next).unwrap();
            assert_eq!(board, original);
        }
    }
}
