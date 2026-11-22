use crate::board::Via;

use super::ExportError;
use super::formatting::format_mm_6;

pub fn render_excellon_drill(vias: &[Via]) -> Result<String, ExportError> {
    let holes = vias.iter().map(|via| DrillHit {
        id: via.uuid,
        position: via.position,
        slot_end: None,
        diameter: via.drill,
    });
    render_excellon_hits(holes)
}

/// A physical NC drill operation can belong to a via, a terminal or a mechanical feature.
#[derive(Debug, Clone, Copy)]
pub struct DrillHit {
    pub id: uuid::Uuid,
    pub position: crate::ir::geometry::Point,
    pub slot_end: Option<crate::ir::geometry::Point>,
    pub diameter: i64,
}

pub fn render_excellon_hits(
    hits: impl IntoIterator<Item = DrillHit>,
) -> Result<String, ExportError> {
    let mut hits: Vec<_> = hits.into_iter().collect();
    if hits.iter().any(|hit| hit.diameter <= 0) {
        return Err(ExportError::InvalidViaDrill);
    }

    if hits.iter().any(|h| h.slot_end == Some(h.position)) {
        return Err(ExportError::InvalidDrillSlot);
    }
    let mut drills = hits.iter().map(|hit| hit.diameter).collect::<Vec<_>>();
    drills.sort_unstable();
    drills.dedup();

    let mut lines = vec![String::from("M48"), String::from("METRIC,TZ")];
    for (idx, drill) in drills.iter().enumerate() {
        let tool_code = idx + 1;
        lines.push(format!("T{tool_code:02}C{}", format_mm_6(*drill)));
    }
    lines.push(String::from("%"));

    hits.sort_by(|a, b| {
        a.diameter
            .cmp(&b.diameter)
            .then_with(|| a.position.x.cmp(&b.position.x))
            .then_with(|| a.position.y.cmp(&b.position.y))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut current_tool = None;
    for hit in hits {
        let tool_code = drills
            .binary_search(&hit.diameter)
            .expect("known drill tool")
            + 1;
        if current_tool != Some(tool_code) {
            lines.push(format!("T{tool_code:02}"));
            current_tool = Some(tool_code);
        }
        let coordinate =
            |p: crate::ir::geometry::Point| format!("X{}Y{}", format_mm_6(p.x), format_mm_6(p.y));
        if let Some(end) = hit.slot_end {
            lines.push(format!(
                "{}G85{}",
                coordinate(hit.position),
                coordinate(end)
            ));
            lines.push("G05".into());
        } else {
            lines.push(coordinate(hit.position));
        }
    }

    lines.push(String::from("M30"));
    Ok(lines.join("\n") + "\n")
}
