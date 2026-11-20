//! Library transport preserves engine authority and the caller's declared origin.
use super::*;
use eda_engine::substrate::CommitSource;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    store_path: PathBuf,
    request: Value,
    source: Option<String>,
}

fn parse(value: Value) -> Result<(Params, CommitSource), String> {
    let params: Params = serde_json::from_value(value).map_err(|error| error.to_string())?;
    let source = match params.source.as_deref() {
        None | Some("tool") => CommitSource::Tool,
        Some("assistant") => CommitSource::Assistant,
        Some("manual") => CommitSource::Manual,
        Some(other) => {
            return Err(format!(
                "library.store source must be \"tool\", \"assistant\" or \"manual\", got \"{other}\""
            ));
        }
    };
    Ok((params, source))
}

pub(super) fn response(engine: &mut Engine, id: Value, value: Value) -> JsonRpcResponse {
    let (params, source) = match parse(value) {
        Ok(parsed) => parsed,
        Err(error) => return error_response(id, -32602, &format!("invalid params: {error}")),
    };
    match engine.library_store_request_in_session(&params.store_path, params.request, source) {
        Ok(value) => success_response(id, value),
        Err(error) => error_response(id, -32060, &error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins_default_to_tool_and_require_exact_supported_labels() {
        for (label, expected) in [
            (None, CommitSource::Tool),
            (Some("tool"), CommitSource::Tool),
            (Some("assistant"), CommitSource::Assistant),
            (Some("manual"), CommitSource::Manual),
        ] {
            let mut value = json!({"store_path":"unused.sqlite","request":{"source":"manual"}});
            if let Some(label) = label {
                value["source"] = json!(label);
            }
            let (_, source) = parse(value).unwrap();
            assert_eq!(source, expected);
        }
        for label in ["Manual", "test", "cli", " manual", ""] {
            let result = response(
                &mut Engine::new().unwrap(),
                json!(7),
                json!({
                    "store_path":"unused.sqlite","request":{},"source":label
                }),
            );
            assert_eq!(result.error.unwrap().code, -32602);
        }
    }

    #[test]
    fn transport_cannot_set_host_resource_policy() {
        for field in ["limits", "policy", "metadata_bytes"] {
            let mut value = json!({"store_path":"unused.sqlite","request":{}});
            value[field] = json!(1_000_000);
            assert_eq!(
                response(&mut Engine::new().unwrap(), json!(8), value)
                    .error
                    .unwrap()
                    .code,
                -32602
            );
        }
    }
}
