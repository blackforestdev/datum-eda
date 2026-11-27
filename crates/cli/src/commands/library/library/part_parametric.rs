use super::*;

fn set_native_project_pool_part_parametric(
    root: &Path,
    pool_path: &str,
    part_id: Uuid,
    mode: String,
    params: Vec<String>,
    typed_params: Vec<String>,
) -> Result<NativeProjectPoolLibraryObjectMutationView> {
    validate_project_local_pool_path(pool_path)?;
    let mut parsed_params = serde_json::Map::new();
    for (param, typed) in params
        .into_iter()
        .map(|p| (p, false))
        .chain(typed_params.into_iter().map(|p| (p, true)))
    {
        let (key, value) = param
            .split_once('=')
            .ok_or_else(|| anyhow::anyhow!("part parametric entry must be key=value"))?;
        let key = key.trim();
        if key.is_empty() {
            bail!("part parametric key must be non-empty");
        }
        let value = if typed {
            let raw = serde_json::from_str(value)?;
            eda_engine::pool::parametric::check_numeric_precision(value.as_bytes(), &raw)?;
            let defined: eda_engine::pool::parametric::DefinedParameter =
                serde_json::from_str(value)?;
            serde_json::to_value(defined)?
        } else {
            serde_json::Value::String(value.to_owned())
        };
        if parsed_params.insert(key.to_string(), value).is_some() {
            bail!("duplicate part parametric key {key}");
        }
    }
    let relative_path = pool_library_relative_path(pool_path, "parts", part_id);
    let previous_object = read_project_pool_object_payload(root, &relative_path, part_id)?;
    let mut object = previous_object.clone();
    let object_map = object
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!("part {part_id} payload is not an object"))?;
    match mode.as_str() {
        "merge" => {
            let parametric = object_map
                .entry("parametric".to_string())
                .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
            let parametric_map = parametric.as_object_mut().ok_or_else(|| {
                anyhow::anyhow!("part {part_id} parametric field is not an object")
            })?;
            for (key, value) in parsed_params {
                parametric_map.insert(key, value);
            }
        }
        "replace" => {
            object_map.insert(
                "parametric".to_string(),
                serde_json::Value::Object(parsed_params),
            );
        }
        other => bail!("unsupported part parametric mode {other}; expected merge or replace"),
    }
    commit_pool_library_operations(
        root,
        format!("set native pool part {part_id} parametric fields"),
        None,
        vec![PoolLibraryOperationSpec::Set {
            target: PoolLibraryObjectTarget::new(pool_path, "parts", part_id),
            object,
        }],
    )?;
    pool_library_mutation_view(
        root,
        "set_part_parametric",
        pool_path,
        "parts",
        part_id,
        &relative_path,
    )
}

impl ProjectSetPoolPartParametricArgs {
    pub(crate) fn run(self, format: &OutputFormat) -> Result<(String, i32)> {
        let Self {
            path,
            pool,
            part_uuid,
            mode,
            params,
            typed_params,
        } = self;
        Ok((
            render_output(
                format,
                &set_native_project_pool_part_parametric(
                    &path,
                    &pool,
                    part_uuid,
                    mode,
                    params,
                    typed_params,
                )?,
            ),
            0,
        ))
    }
}
