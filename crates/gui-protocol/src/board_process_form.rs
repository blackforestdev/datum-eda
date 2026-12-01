//! Project-scoped mask and paste review. All geometry comes from the engine.
use super::{AuthoringViewBasis, board_authoring_controls::BoardFieldBuffer};
use crate::{PaneContent, ReviewWorkspaceState};
use eda_engine::ir::units::{LengthUnit, parse_fixed_length};
use eda_engine::pool::process::{ProcessFace, ProcessSourceCapability};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessField {
    Basis,
    Mask,
    Paste,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessControl {
    Open,
    Field(ProcessField),
    Face { front: bool, mask: bool },
    Preview,
    Adopt,
    Apply,
    Cancel,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessSettings {
    pub mask_expansion_nm: i64,
    pub paste_reduction_nm: i64,
    pub basis: String,
    pub capability: ProcessSourceCapability,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ProcessLayer {
    pub id: i32,
    pub name: String,
    pub kind: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ProcessPadRow {
    pub pad_id: Uuid,
    pub reference: String,
    pub pad_name: String,
    pub reason: Option<String>,
    pub mask: String,
    pub paste: String,
    pub mask_layers: Vec<i32>,
    pub paste_layers: Vec<i32>,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ProcessReview {
    pub project_id: Uuid,
    pub model_revision: String,
    pub transaction_tip: Option<Uuid>,
    pub capability: Option<ProcessSourceCapability>,
    pub layers: Vec<ProcessLayer>,
    pub needs_adoption: bool,
    pub pads: Vec<ProcessPadRow>,
    pub review_hash: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardProcessForm {
    pub basis: AuthoringViewBasis,
    pub tip: Option<Uuid>,
    pub root: std::path::PathBuf,
    pub session: Uuid,
    pub fields: [BoardFieldBuffer; 3],
    pub focus: ProcessControl,
    pub inspection: Option<ProcessReview>,
    pub preview: Option<ProcessReview>,
    pub capability: Option<ProcessSourceCapability>,
    pub pending: bool,
    pub refusal: Option<String>,
}
impl BoardProcessForm {
    pub fn capture(state: &ReviewWorkspaceState) -> Result<Self, String> {
        let basis = AuthoringViewBasis::capture(state, state.ui.layout.focused)?;
        if basis.content != PaneContent::Board {
            return Err("Focus the native PCB editor".into());
        }
        let root = super::board_routing::native_root(state)?;
        let tip = state
            .supervision
            .journal
            .accepted_transaction_tip
            .as_deref()
            .map(str::parse)
            .transpose()
            .map_err(|_| "Current project history is unavailable")?;
        Ok(Self {
            basis,
            tip,
            root,
            session: Uuid::new_v4(),
            fields: Default::default(),
            focus: ProcessControl::Field(ProcessField::Basis),
            inspection: None,
            preview: None,
            capability: None,
            pending: false,
            refusal: None,
        })
    }

    pub fn current(&self, state: &ReviewWorkspaceState) -> bool {
        self.basis.is_current(state, state.ui.layout.focused)
            && super::board_routing::native_root(state).is_ok_and(|r| r == self.root)
            && self.tip.map(|v| v.to_string()) == state.supervision.journal.accepted_transaction_tip
    }

    pub fn receive(&mut self, review: ProcessReview, preview: bool) -> Result<(), String> {
        if review.project_id != self.basis.project
            || review.model_revision != self.basis.revision
            || review.transaction_tip != self.tip
        {
            return Err("Board or history changed during process review".into());
        }
        if preview {
            self.preview = Some(review);
        } else {
            self.capability = review.capability.clone().or_else(|| {
                let mut copper = review.layers.iter().filter(|l| l.kind == "copper");
                let front = copper.next()?.id;
                let back = copper.next_back().map_or(front, |l| l.id);
                use crate::BoardLayerRole::{BackMask, BackPaste, FrontMask, FrontPaste};
                let unique = |role| {
                    let mut matches = review.layers.iter().filter(|l| {
                        crate::board_layer_role::declared_layer_role(&l.name, &l.kind) == role
                    });
                    let id = matches.next()?.id;
                    matches.next().is_none().then_some(id)
                };
                let face = |copper_layer, mask, paste| ProcessFace {
                    copper_layer,
                    mask_layer: unique(mask),
                    paste_layer: unique(paste),
                };
                Some(ProcessSourceCapability {
                    version: 1,
                    front: face(front, FrontMask, FrontPaste),
                    back: face(back, BackMask, BackPaste),
                })
            });
            self.inspection = Some(review);
        }
        Ok(())
    }

    pub fn cycle_face(&mut self, front: bool, mask: bool) {
        let Some(review) = self.inspection.as_ref().filter(|r| r.needs_adoption) else {
            return;
        };
        let Some(capability) = &mut self.capability else {
            return;
        };
        let face = if front {
            &mut capability.front
        } else {
            &mut capability.back
        };
        let slot = if mask {
            &mut face.mask_layer
        } else {
            &mut face.paste_layer
        };
        let mut choices = std::iter::once(None).chain(
            review
                .layers
                .iter()
                .filter(|l| l.kind == if mask { "mask" } else { "paste" })
                .map(|l| Some(l.id)),
        );
        choices.find(|candidate| candidate == slot);
        *slot = choices.next().flatten();
        self.invalidate_preview();
    }

    pub fn invalidate_preview(&mut self) {
        self.preview = None;
        self.refusal = None;
    }

    pub fn settings(&self) -> Result<ProcessSettings, String> {
        let length = |f: ProcessField| {
            let token = self.fields[f as usize].text.trim();
            parse_fixed_length(token, LengthUnit::Micrometer)
                .map_err(|_| "Enter a mask expansion and paste reduction in µm")
                .and_then(|value| {
                    (value.get() >= 0)
                        .then_some(value.get())
                        .ok_or("Enter nonnegative per-edge expansion and reduction")
                })
        };
        let basis = self.fields[ProcessField::Basis as usize].text.trim();
        if basis.is_empty() {
            return Err("Enter the process rule, source and revision".into());
        }
        Ok(ProcessSettings {
            basis: basis.into(),
            mask_expansion_nm: length(ProcessField::Mask)?,
            paste_reduction_nm: length(ProcessField::Paste)?,
            capability: self
                .capability
                .clone()
                .ok_or("Board copper stackup unavailable")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placed_process_form_requires_reviewed_layers_source_and_exact_margins() {
        let project = Uuid::new_v4();
        let basis = AuthoringViewBasis {
            project,
            source: Uuid::new_v4(),
            pane: crate::PaneId(0),
            content: PaneContent::Board,
            revision: "saved".into(),
            document: None,
        };
        let mut form = BoardProcessForm {
            basis,
            tip: None,
            root: "board".into(),
            session: Uuid::new_v4(),
            fields: Default::default(),
            focus: ProcessControl::Open,
            inspection: None,
            preview: None,
            capability: None,
            pending: false,
            refusal: None,
        };
        let layer = |id, name: &str, kind: &str| ProcessLayer {
            id,
            name: name.into(),
            kind: kind.into(),
        };
        let review = ProcessReview {
            project_id: project,
            model_revision: "saved".into(),
            transaction_tip: None,
            capability: None,
            layers: vec![
                layer(1, "Top Copper", "copper"),
                layer(2, "Top Mask", "mask"),
                layer(3, "F.Mask", "mask"),
                layer(4, "Top Paste", "paste"),
            ],
            needs_adoption: true,
            pads: vec![],
            review_hash: None,
        };
        form.receive(review.clone(), false).unwrap();
        let cap = form.capability.as_ref().unwrap();
        assert_eq!(cap.front.mask_layer, None);
        assert_eq!(cap.front.paste_layer, Some(4));
        assert_eq!(cap.back.paste_layer, None);
        assert!(form.settings().is_err());
        form.fields[0].text = "Shop trial A".into();
        form.fields[1].text = "12.345".into();
        form.fields[2].text = "3".into();
        let settings = form.settings().unwrap();
        assert_eq!(
            (settings.mask_expansion_nm, settings.paste_reduction_nm),
            (12345, 3000)
        );
        let mut proposed = review.clone();
        proposed.review_hash = Some("exact".into());
        form.receive(proposed.clone(), true).unwrap();
        assert!(form.preview.is_some());
        form.cycle_face(true, true);
        assert!(form.preview.is_none());
        assert_eq!(
            form.settings().unwrap().capability.front.mask_layer,
            Some(2)
        );
        proposed.transaction_tip = Some(Uuid::new_v4());
        assert!(form.receive(proposed, true).is_err());
        assert!(form.preview.is_none());
    }
}
