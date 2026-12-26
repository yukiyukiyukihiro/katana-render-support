use super::*;
#[test]
fn materialized_paths_are_versioned() {
    assert!(
        asset()
            .materialized_path()
            .ends_with("vendor/test-runtime/1.2.3/asset.bin")
    );
}

#[test]
fn materialize_writes_missing_asset_file() {
    let path = test_path("missing-asset.bin");
    remove_parent(&path);

    let result = asset().materialize_at(path.clone());

    assert!(matches!(result, Ok(written) if written == path));
    assert!(matches!(std::fs::read(&path), Ok(bytes) if bytes == b"asset-bytes"));
    remove_parent(&path);
}

#[test]
fn materialize_reports_empty_path_and_read_errors() {
    let empty_path = asset().materialize_at(std::path::PathBuf::new());
    assert!(matches!(empty_path, Err(error) if error.contains("parent")));

    let path = test_path("runtime-directory");
    remove_parent(&path);
    assert!(std::fs::create_dir_all(&path).is_ok());
    assert!(asset().materialize_at(path.clone()).is_err());
    remove_parent(&path);
}

#[test]
fn materialize_replaces_different_existing_asset_file() {
    let path = test_path("stale-asset.bin");
    remove_parent(&path);
    std::fs::create_dir_all(path.parent().expect("test parent")).expect("create parent");
    std::fs::write(&path, b"stale").expect("write stale");

    assert!(asset().materialize_at(path.clone()).is_ok());
    assert_eq!(
        std::fs::read(path.clone()).expect("read asset"),
        b"asset-bytes"
    );
    remove_parent(&path);
}

#[test]
fn materialize_keeps_same_existing_asset_file() {
    let path = test_path("current-asset.bin");
    remove_parent(&path);
    assert!(asset().materialize_at(path.clone()).is_ok());
    assert!(asset().materialize_at(path.clone()).is_ok());
    remove_parent(&path);
}

#[test]
fn materialize_is_safe_for_parallel_callers() {
    let path = test_path("parallel-asset.bin");
    remove_parent(&path);
    let handles = (0..PARALLEL_MATERIALIZE_THREADS)
        .map(|_| {
            let thread_path = path.clone();
            std::thread::spawn(move || asset().materialize_at(thread_path))
        })
        .collect::<Vec<_>>();

    for handle in handles {
        assert!(matches!(handle.join(), Ok(Ok(written)) if written == path));
    }
    assert_eq!(
        std::fs::read(path.clone()).expect("read asset"),
        b"asset-bytes"
    );
    remove_parent(&path);
}

#[test]
fn lazy_bytes_callback_and_error_are_preserved() {
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let observed = Arc::clone(&calls);
    let delayed = RuntimeAsset::new("test-runtime", "1.2.3", "delayed.bin", move || {
        observed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(b"delayed")
    });
    assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 0);
    assert_eq!(delayed.bytes().expect("bytes"), b"delayed");
    assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 1);

    let failing = RuntimeAsset::new("test-runtime", "1.2.3", "failing.bin", || {
        Err("asset bytes unavailable".to_string())
    });
    assert_eq!(failing.bytes(), Err("asset bytes unavailable".to_string()));
}
