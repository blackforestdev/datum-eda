use super::*;

pub(crate) fn inspect_excellon_drill(
    drill_path: &Path,
) -> Result<NativeProjectExcellonDrillInspectionView> {
    let contents = std::fs::read_to_string(drill_path)
        .with_context(|| format!("failed to read {}", drill_path.display()))?;

    inspect_excellon_contents(drill_path, &contents)
}

pub(crate) fn inspect_excellon_contents(
    drill_path: &Path,
    contents: &str,
) -> Result<NativeProjectExcellonDrillInspectionView> {
    use eda_engine::ir::units::{LengthUnit, parse_fixed_length};
    let nm = |s: &str| {
        parse_fixed_length(s, LengthUnit::Millimeter)
            .map(|v| v.get())
            .map_err(|e| anyhow::anyhow!("invalid NC metric length: {e:?}"))
    };
    let mut plated = None;
    let point = |line: &str| -> Result<(i64, i64)> {
        let (x, y) = line
            .strip_prefix('X')
            .context("missing drill X coordinate")?
            .split_once('Y')
            .context("missing drill Y coordinate")?;
        Ok((nm(x)?, nm(y)?))
    };
    let mut positions: BTreeMap<String, Vec<crate::DrillPath>> = BTreeMap::new();
    let mut operations = Vec::new();
    let mut slot_count = 0;
    let mut metric = false;
    let mut tools = BTreeMap::<String, NativeProjectExcellonDrillToolView>::new();
    let mut current_tool = None::<String>;
    let mut hit_count = 0usize;

    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line == "M48" || line == "%" || line == "M30" {
            continue;
        }
        let file_class = if let Some(value) = line.strip_prefix(";TYPE=") {
            Some(match value {
                "PLATED" => true,
                "NON_PLATED" => false,
                _ => bail!("unsupported NC plating class {value}"),
            })
        } else if let Some(function) = line.strip_prefix("; #@! TF.FileFunction,") {
            match function.split(',').next() {
                Some("Plated") => Some(true),
                Some("NonPlated") => Some(false),
                _ => None,
            }
        } else {
            None
        };
        if let Some(class) = file_class {
            if plated.replace(class).is_some_and(|old| old != class) {
                bail!("conflicting NC plating classes");
            }
            continue;
        }
        if matches!(line, "METRIC,TZ" | "METRIC") {
            metric = true;
            continue;
        }
        if line.starts_with(';') || matches!(line, "G90" | "G05" | "FMAT,2") {
            continue;
        }
        if let Some(rest) = line.strip_prefix('T') {
            if let Some((tool_digits, diameter)) = rest.split_once('C') {
                let tool = format!("T{tool_digits}");
                tools.insert(
                    tool.clone(),
                    NativeProjectExcellonDrillToolView {
                        tool,
                        diameter_mm: render_mm_6(nm(diameter)?),
                        hits: 0,
                    },
                );
                continue;
            }
            current_tool = Some(format!("T{rest}"));
            continue;
        }
        if line.starts_with('X') {
            let tool = current_tool.clone().with_context(|| {
                format!("drill hit without active tool in {}", drill_path.display())
            })?;
            let entry = tools.get_mut(&tool).with_context(|| {
                format!(
                    "drill hit references unknown tool `{tool}` in {}",
                    drill_path.display()
                )
            })?;
            let (start, end) = match line.split_once("G85") {
                Some((a, b)) => {
                    let (start, end) = (point(a)?, point(b)?);
                    anyhow::ensure!(start != end, "zero-length G85 drill slot");
                    slot_count += 1;
                    (start, Some(end))
                }
                None => (point(line)?, None),
            };
            let path = crate::DrillPath { start, end };
            operations.push((tool, path));
            positions
                .entry(entry.diameter_mm.clone())
                .or_default()
                .push(match path.end {
                    Some(end) if end < path.start => crate::DrillPath {
                        start: end,
                        end: Some(path.start),
                    },
                    _ => path,
                });
            entry.hits += 1;
            hit_count += 1;
            continue;
        }
        bail!(
            "unsupported Excellon operation {line} in {}",
            drill_path.display()
        );
    }

    for points in positions.values_mut() {
        points.sort_unstable();
    }
    Ok(NativeProjectExcellonDrillInspectionView {
        plated,
        positions,
        operations,
        slot_count,
        action: "inspect_excellon_drill".to_string(),
        drill_path: drill_path.display().to_string(),
        metric,
        tool_count: tools.len(),
        hit_count,
        tools: tools.into_values().collect(),
    })
}

pub(crate) fn compare_native_project_excellon_drill(
    root: &Path,
    drill_path: &Path,
) -> Result<NativeProjectExcellonDrillComparisonView> {
    let (project, model) = crate::commands::gerber::artwork::load_output_board_and_model(root)?;
    let drill_hits = query_native_project_drill_hits(&project, &model)?;
    let projection = render_native_project_excellon_drill_projection_from_hits(
        &project,
        &model,
        &drill_hits,
        "excellon_drill",
        "datum.production_projection.excellon_drill.v1",
    )?;
    let expected = inspect_excellon_contents(drill_path, &projection.excellon)?;
    let actual = inspect_excellon_drill(drill_path)?;
    if expected.plated != actual.plated {
        bail!(
            "NC plating differs: expected {:?}, read {:?}",
            expected.plated,
            actual.plated
        );
    }
    let expected_tools = &expected.tools;

    let expected_by_diameter = expected_tools
        .iter()
        .map(|tool| (tool.diameter_mm.clone(), tool.hits))
        .collect::<BTreeMap<_, _>>();
    let actual_by_diameter = actual
        .tools
        .iter()
        .map(|tool| (tool.diameter_mm.clone(), tool.hits))
        .collect::<BTreeMap<_, _>>();

    let matched = expected_by_diameter
        .iter()
        .filter_map(|(diameter, expected_hits)| {
            actual_by_diameter
                .get(diameter)
                .filter(|actual_hits| {
                    **actual_hits == *expected_hits
                        && expected.positions.get(diameter) == actual.positions.get(diameter)
                })
                .map(|_| diameter.clone())
        })
        .collect::<Vec<_>>();
    let missing = expected_by_diameter
        .keys()
        .filter(|diameter| !actual_by_diameter.contains_key(*diameter))
        .cloned()
        .collect::<Vec<_>>();
    let extra = actual_by_diameter
        .keys()
        .filter(|diameter| !expected_by_diameter.contains_key(*diameter))
        .cloned()
        .collect::<Vec<_>>();
    let hit_drift = expected_by_diameter
        .iter()
        .filter_map(|(diameter, expected_hits)| {
            actual_by_diameter.get(diameter).and_then(|actual_hits| {
                if actual_hits == expected_hits
                    && expected.positions.get(diameter) == actual.positions.get(diameter)
                {
                    None
                } else {
                    Some(NativeProjectExcellonDrillHitDriftView {
                        diameter_mm: diameter.clone(),
                        expected_hits: *expected_hits,
                        actual_hits: *actual_hits,
                    })
                }
            })
        })
        .collect::<Vec<_>>();

    Ok(NativeProjectExcellonDrillComparisonView {
        action: "compare_excellon_drill".to_string(),
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        drill_path: drill_path.display().to_string(),
        expected_tool_count: expected_tools.len(),
        actual_tool_count: actual.tools.len(),
        expected_hit_count: drill_hits.len(),
        actual_hit_count: actual.hit_count,
        matched_count: matched.len(),
        missing_count: missing.len(),
        extra_count: extra.len(),
        hit_drift_count: hit_drift.len(),
        matched,
        missing,
        extra,
        hit_drift,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn g85_paths_compare_as_slots_and_preview_keeps_program_order() {
        let read = |moves: &str| {
            inspect_excellon_contents(
                Path::new("npth.drl"),
                &format!(
                    "M48\n; #@! TF.FileFunction,NonPlated,1,2,NPTH\nMETRIC\nT1C2.000\n%\nT1\n{moves}\nM30\n"
                ),
            )
        };
        let a = read("X25.85Y26.50G85X26.65Y26.50\nG05").unwrap();
        let b = read("X26.65Y26.50G85X25.85Y26.50\nG05").unwrap();
        assert_eq!(a.plated, Some(false));
        assert_eq!((a.slot_count, a.hit_count), (1, 1));
        assert_eq!(a.positions, b.positions);
        assert_ne!(a.operations, b.operations);
        assert_ne!(a.positions, read("X25.85Y26.50").unwrap().positions);
        assert!(read("G01X25.85Y26.50").is_err());
    }
}
