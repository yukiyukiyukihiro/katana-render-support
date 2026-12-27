use super::super::{RuntimeAsset, runtime_asset_error};
use super::{asset, remove_parent, test_path};

#[test]
fn materialize_propagates_lazy_bytes_error_before_writing() {
    let path = test_path("failing-materialize.bin");
    remove_parent(&path);
    let failing = RuntimeAsset::new("test-runtime", "1.2.3", "failing.bin", || {
        Err("asset bytes unavailable".to_string())
    });

    assert_eq!(
        failing.materialize_at(path.clone()),
        Err("asset bytes unavailable".to_string())
    );
    assert!(!path.exists());
    remove_parent(&path);
}

#[cfg(all(
    feature = "test-support",
    any(target_os = "macos", target_os = "linux")
))]
#[test]
fn failed_temporary_write_keeps_another_writers_file() -> Result<(), Box<dyn std::error::Error>> {
    use crate::test_support::file_size_limit::FileSizeLimitTest;
    FileSizeLimitTest::run_in_child(
        module_path!(),
        "failed_temporary_write_keeps_another_writers_file",
        failed_temporary_write_case,
    )
}

#[cfg(all(
    feature = "test-support",
    any(target_os = "macos", target_os = "linux")
))]
fn failed_temporary_write_case() -> Result<(), Box<dyn std::error::Error>> {
    use crate::test_support::file_size_limit::FileSizeLimitTest;
    use std::sync::atomic::Ordering;
    let directory = tempfile::tempdir()?;
    let output = directory.path().join("asset.bin");
    let sequence = super::super::RUNTIME_ASSET_WRITE_SEQUENCE.load(Ordering::Relaxed);
    let reserved = directory
        .path()
        .join(format!(".asset.bin.{}.{sequence}.tmp", std::process::id()));
    std::fs::write(&reserved, "other writer")?;

    let result = FileSizeLimitTest::with_zero_limit(|| asset().materialize_at(output.clone()))?;
    assert_eq!(
        result,
        Err(runtime_asset_error(FileSizeLimitTest::limit_error()))
    );
    assert!(!output.try_exists()?);
    assert_eq!(std::fs::read(&reserved)?, b"other writer");
    let remaining = std::fs::read_dir(directory.path())?.count();
    assert_eq!(
        remaining, 1,
        "the failing writer must remove its own temporary file"
    );

    let blocked = directory.path().join("not-a-directory");
    std::fs::write(&blocked, b"file")?;
    assert!(asset().create_temporary_file(&blocked).is_err());
    Ok(())
}

#[test]
fn runtime_asset_error_keeps_io_error_message() {
    let error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied");
    assert_eq!(runtime_asset_error(error), "denied");
}

#[test]
fn runtime_asset_cleanup_and_read_error_paths_are_explicit() {
    let temporary = test_path("cleanup.tmp");
    std::fs::create_dir_all(temporary.parent().expect("test parent")).expect("create parent");
    std::fs::write(&temporary, b"temporary").expect("write temporary");
    let error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "rename denied");
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&temporary)
        .expect("open temporary");
    let cleanup = RuntimeAsset::<fn() -> Result<&'static [u8], String>>::cleanup_temp_and_report(
        temporary.clone(),
        file,
        error,
    );
    assert_eq!(cleanup, Err("rename denied".to_string()));
    assert!(!temporary.exists());

    let directory = test_path("read-error");
    std::fs::create_dir_all(&directory).expect("create directory");
    assert!(asset().exists_with_same_bytes(&directory).is_err());
    remove_parent(&directory);
}

#[test]
fn exclusive_temporary_creation_keeps_existing_bytes() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let temporary = directory.path().join("asset.tmp");
    std::fs::write(&temporary, b"existing").expect("write existing file");

    let error =
        super::super::open_temporary_file(&temporary).expect_err("existing file must be retained");
    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(
        std::fs::read(temporary).expect("read existing file"),
        b"existing"
    );
}

#[test]
fn failed_cleanup_keeps_a_replaced_third_party_file() {
    let temporary = test_path("cleanup-replaced.tmp");
    remove_parent(&temporary);
    std::fs::create_dir_all(temporary.parent().expect("test parent")).expect("create parent");
    std::fs::write(&temporary, b"owned").expect("write temporary");
    let file = std::fs::OpenOptions::new()
        .read(true)
        .open(&temporary)
        .expect("open temporary");
    let replacement = temporary.with_extension("replacement");
    std::fs::write(&replacement, b"third-party").expect("write replacement");
    std::fs::rename(&replacement, &temporary).expect("replace temporary path");
    super::super::cleanup_created_temp_file(&temporary, file);
    assert_eq!(
        std::fs::read(&temporary).expect("read replacement"),
        b"third-party"
    );
    remove_parent(&temporary);
}

#[test]
fn runtime_asset_reports_rename_failure_after_temporary_write() {
    let destination = test_path("rename-destination");
    remove_parent(&destination);
    std::fs::create_dir_all(&destination).expect("create destination directory");
    let parent = destination.parent().expect("test parent");
    assert!(asset().write_atomically(&destination, parent).is_err());
    remove_parent(&destination);
}
