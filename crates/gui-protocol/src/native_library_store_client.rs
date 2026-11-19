//! Manual library service requests share the owned companion and its RPC errors.
use super::*;

impl NativeProjectClient {
    /// Call on the application worker. The engine owns validation and persistence.
    pub fn library_store_request(&self, store_path: &Path, request: Value) -> Result<Value> {
        let store_path = serde_json::to_value(store_path)
            .context("library store path cannot be represented in JSON")?;
        self.call(
            "library.store",
            json!({"store_path":store_path,"request":request,"source":"manual"}),
            Uuid::new_v4(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    #[test]
    fn user_route_preserves_engine_result_and_refusal_without_retry() {
        let directory =
            std::env::temp_dir().join(format!("datum-library-store-{}", Uuid::new_v4()));
        std::fs::create_dir(&directory).unwrap();
        let socket = directory.join("engine.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let result = json!({"generation":9,"unknown":{"retained":[null,true,"raw"]}});
        let expected = result.clone();
        let worker = std::thread::spawn(move || {
            for response in [
                json!({"result":result}),
                json!({"error":{
                    "code":-32060,"message":"stale library generation"
                }}),
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut line = String::new();
                BufReader::new(stream.try_clone().unwrap())
                    .read_line(&mut line)
                    .unwrap();
                let request: Value = serde_json::from_str(&line).unwrap();
                assert_eq!(request["method"], "library.store");
                assert_eq!(request["params"]["source"], "manual");
                assert_eq!(request["params"]["store_path"], "library.sqlite");
                assert_eq!(request["params"]["request"], json!({"action":"inspect"}));
                let mut response = response;
                response["id"] = request["id"].clone();
                response["jsonrpc"] = json!("2.0");
                serde_json::to_writer(&mut stream, &response).unwrap();
                stream.write_all(b"\n").unwrap();
            }
        });
        let client = NativeProjectClient {
            child: Command::new("true").spawn().unwrap(),
            directory,
            socket,
        };
        use std::os::unix::ffi::OsStringExt;
        let invalid_path = PathBuf::from(std::ffi::OsString::from_vec(vec![0xff]));
        let error = client
            .library_store_request(&invalid_path, json!({"action":"inspect"}))
            .unwrap_err();
        assert!(error.to_string().contains("library store path"));
        assert_eq!(
            client
                .library_store_request(Path::new("library.sqlite"), json!({"action":"inspect"}))
                .unwrap(),
            expected
        );
        let error = client
            .library_store_request(Path::new("library.sqlite"), json!({"action":"inspect"}))
            .unwrap_err();
        assert!(error.to_string().contains("stale library generation"));
        worker.join().unwrap();
    }
}
