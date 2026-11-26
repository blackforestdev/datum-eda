//! Existing drawings can discard their archived pin numbers.
use super::*;

impl LibraryDraft {
    pub fn has_anchor_designator_control(&self) -> bool {
        self.anchor_designator().is_some()
    }

    pub fn clear_anchor_designator(&mut self) -> Result<&'static str, String> {
        let id = self
            .electrical
            .anchor_id
            .filter(|_| self.has_anchor_designator_control())
            .ok_or("Select a saved anchor with an archived pin designator")?;
        self.electrical.cleared_designators.insert(id);
        self.preview = None;
        self.refusal = None;
        Ok("anchor_pin")
    }

    pub fn anchor_designator(&self) -> Option<&str> {
        let id = self.electrical.anchor_id?;
        if self.create || self.electrical.cleared_designators.contains(&id) {
            return None;
        }
        self.electrical.original.as_ref()?["pin_anchors"]
            .as_array()?
            .iter()
            .find(|row| row["pin"].as_str().and_then(|pin| pin.parse().ok()) == Some(id))
            .and_then(|row| row["number"].as_str())
    }

    pub(super) fn anchor_designator_request(
        &self,
        original: &Value,
        fields: &mut Map<String, Value>,
    ) {
        let edits: Vec<_> = original["pin_anchors"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(index, row)| {
                let id: Uuid = row["pin"].as_str()?.parse().ok()?;
                self.electrical
                    .cleared_designators
                    .contains(&id)
                    .then(|| json!({"index":index,"previous":row,"number":null}))
            })
            .collect();
        if !edits.is_empty() {
            fields.insert("anchor_designators".into(), edits.into());
        }
    }
}
