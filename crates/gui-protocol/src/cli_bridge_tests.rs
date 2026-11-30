use super::*;

#[test]
fn failed_resolution_retries_and_success_is_reused() {
    let cache = Mutex::new(None);
    let first = cached_companion(&cache, || bail!("temporary build refusal"));
    assert_eq!(first.unwrap_err().to_string(), "temporary build refusal");
    assert!(cache.lock().unwrap().is_none());
    assert_eq!(
        cached_companion(&cache, || Ok("matching-companion".to_owned())).unwrap(),
        "matching-companion"
    );
    assert_eq!(
        cached_companion(&cache, || panic!("successful resolution must be reused")).unwrap(),
        "matching-companion"
    );
}

#[test]
fn request_waits_for_in_flight_resolution() {
    use std::sync::mpsc;
    let cache = Mutex::new(None);
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (waiting_tx, waiting_rx) = mpsc::channel();
    let (finished_tx, finished_rx) = mpsc::channel();
    std::thread::scope(|scope| {
        let cache = &cache;
        let first = scope.spawn(move || {
            cached_companion(cache, || {
                entered_tx.send(()).unwrap();
                release_rx.recv().unwrap();
                Ok("matching-companion".to_owned())
            })
        });
        entered_rx.recv().unwrap();
        assert!(matches!(
            cache.try_lock(),
            Err(std::sync::TryLockError::WouldBlock)
        ));
        let second = scope.spawn(move || {
            waiting_tx.send(()).unwrap();
            let result = cached_companion(cache, || panic!("duplicate initializer"));
            finished_tx.send(()).unwrap();
            result
        });
        waiting_rx.recv().unwrap();
        let before_release = finished_rx.recv_timeout(std::time::Duration::from_millis(100));
        release_tx.send(()).unwrap();
        assert!(matches!(
            before_release,
            Err(mpsc::RecvTimeoutError::Timeout)
        ));
        assert_eq!(first.join().unwrap().unwrap(), "matching-companion");
        assert_eq!(second.join().unwrap().unwrap(), "matching-companion");
    });
}

#[test]
fn concurrent_requests_serialize_failure_retry_and_share_success() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let cache = Mutex::new(None);
    let barrier = std::sync::Barrier::new(8);
    let attempts = AtomicUsize::new(0);
    let active = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    barrier.wait();
                    cached_companion(&cache, || {
                        assert_eq!(active.fetch_add(1, Ordering::SeqCst), 0);
                        let attempt = attempts.fetch_add(1, Ordering::SeqCst);
                        std::thread::yield_now();
                        assert_eq!(active.fetch_sub(1, Ordering::SeqCst), 1);
                        if attempt == 0 {
                            bail!("temporary build refusal");
                        }
                        Ok("matching-companion".to_owned())
                    })
                })
            })
            .collect();
        let mut failures = 0;
        for handle in handles {
            match handle.join().unwrap() {
                Ok(binary) => assert_eq!(binary, "matching-companion"),
                Err(error) => {
                    assert_eq!(error.to_string(), "temporary build refusal");
                    failures += 1;
                }
            }
        }
        assert_eq!(failures, 1);
    });
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
    assert_eq!(active.load(Ordering::SeqCst), 0);
}
#[test]
fn companion_build_uses_the_running_executables_target_and_profile() {
    assert_eq!(
        executable_profile_directory(Path::new("/repo/target/debug/datum-gui")),
        Some(PathBuf::from("/repo/target/debug"))
    );
    assert_eq!(
        executable_profile_directory(Path::new("/repo/target/proof/release/deps/protocol-test")),
        Some(PathBuf::from("/repo/target/proof/release"))
    );
}
#[test]
fn stale_companion_requires_cargo_and_fresh_inputs_do_not() {
    let root = std::env::temp_dir().join(format!("datum-cli-freshness-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&root).unwrap();
    let binary = root.join("datum-eda");
    let input = root.join("engine.rs");
    for path in [
        &binary,
        &input,
        &root.join("Cargo.toml"),
        &root.join("Cargo.lock"),
    ] {
        std::fs::write(path, "source").unwrap();
        std::fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(10))
            .unwrap();
    }
    std::fs::write(
        binary.with_extension("d"),
        format!("{}: {}\n", binary.display(), input.display()),
    )
    .unwrap();
    assert!(companion_inputs_are_current(&binary, &root));
    std::fs::File::options()
        .write(true)
        .open(&input)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(11))
        .unwrap();
    assert!(!companion_inputs_are_current(&binary, &root));
    std::fs::remove_file(&input).unwrap();
    assert!(!companion_inputs_are_current(&binary, &root));
    std::fs::remove_dir_all(root).unwrap();
}
