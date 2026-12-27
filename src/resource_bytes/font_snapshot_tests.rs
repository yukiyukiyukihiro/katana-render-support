use super::*;

fn resource_copy(directory: &tempfile::TempDir) -> std::io::Result<PathBuf> {
    let path = directory.path().join("runtime-bundles.sha256");
    /* WHY: ファイルの同一性を扱う経路を、全OSで同じ物理入力から検証する。 */
    std::fs::write(
        &path,
        include_bytes!("../../tests/fixtures/runtime-bundles.sha256"),
    )?;
    Ok(path)
}

fn load_snapshot(
    path: &Path,
    map_immutable: &mut dyn FnMut(u64) -> Option<SharedFontBytes>,
) -> std::io::Result<Arc<FontSnapshot>> {
    ResourceBytes::font_snapshot(path, map_immutable)
}

#[test]
fn font_snapshot_without_reliable_modification_time_is_not_cached() -> std::io::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("font.bin");
    let bytes = b"font snapshot bytes".to_vec();
    std::fs::write(&path, &bytes)?;
    let mut identity = Identity::from_file(&File::open(&path)?)?;
    identity.modified = None;
    let font = Arc::new(FontSnapshot {
        data: FontData::Mapped(identity, Arc::new(bytes.clone())),
    });
    let cache = font_cache();
    publish_font_snapshot(&cache, &path, &font);
    assert!(cache.get(&path).is_none());
    assert_eq!(font.as_ref().as_ref(), bytes);
    Ok(())
}

#[test]
fn font_snapshot_maps_file_bytes_and_reuses_matching_cache_entry() -> std::io::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = resource_copy(&directory)?;
    let bytes = std::fs::read(&path)?;
    let mappings = std::cell::Cell::new(0);
    let mut map = |length| {
        mappings.set(mappings.get() + 1);
        (length == bytes.len() as u64).then(|| Arc::new(bytes.clone()) as SharedFontBytes)
    };
    let mapped = load_snapshot(&path, &mut map)?;
    assert!(mapped.is_immutable_mapping());
    assert_eq!(mapped.as_ref().as_ref(), bytes.as_slice());

    let cached = load_snapshot(&path, &mut map)?;
    assert_eq!(mappings.get(), 1);
    assert!(Arc::ptr_eq(&mapped, &cached));
    assert_eq!(mapped.cache_key(), cached.cache_key());
    Ok(())
}

#[cfg(unix)]
#[test]
fn font_snapshot_propagates_missing_file_before_and_during_mapping() -> std::io::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = resource_copy(&directory)?;
    let original = std::fs::read(&path)?;
    let during_mapping = load_snapshot(&path, &mut |_| {
        std::fs::remove_file(&path).expect("remove the mapped file name");
        Some(Arc::new(original.clone()) as SharedFontBytes)
    });
    assert!(matches!(during_mapping, Err(error) if error.kind() == std::io::ErrorKind::NotFound));
    let before_mapping = load_snapshot(&path, &mut |_| None);
    assert!(matches!(before_mapping, Err(error) if error.kind() == std::io::ErrorKind::NotFound));
    Ok(())
}

#[test]
fn font_snapshot_rejects_stale_mapping_when_file_identity_changes() -> std::io::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = resource_copy(&directory)?;
    let original = std::fs::read(&path)?;
    let result = load_snapshot(&path, &mut |_| {
        std::fs::write(&path, b"shorter resource").expect("change the opened file identity");
        Some(Arc::new(original.clone()) as SharedFontBytes)
    });
    assert!(matches!(result, Err(error) if error.to_string() == "resource changed while reading"));
    assert!(
        FONT_FILES
            .get()
            .and_then(|cache| cache.get(&path))
            .is_none()
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn font_snapshot_uses_opened_bytes_if_the_named_file_is_replaced() -> std::io::Result<()> {
    use std::os::unix::fs::symlink;

    let directory = tempfile::tempdir()?;
    let initial = resource_copy(&directory)?;
    let original = std::fs::read(&initial)?;
    let replacement = directory.path().join("replacement");
    std::fs::write(&replacement, b"different file")?;
    let path = directory.path().join("font-link");
    let new_link = directory.path().join("replacement-link");
    symlink(&initial, &path)?;
    symlink(&replacement, &new_link)?;

    let snapshot = load_snapshot(&path, &mut |_| {
        std::fs::rename(&new_link, &path).expect("replace the opened file name");
        Some(Arc::new(original.clone()) as SharedFontBytes)
    })
    .expect("read the bytes from the original open file");
    assert!(!snapshot.is_immutable_mapping());
    assert_eq!(snapshot.as_ref().as_ref(), original.as_slice());
    assert_eq!(std::fs::read(path)?, b"different file");
    Ok(())
}

#[test]
fn font_snapshot_reloads_owned_bytes_after_truncation() -> std::io::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = resource_copy(&directory)?;
    let original = std::fs::read(&path)?;
    let mapped = load_snapshot(&path, &mut |length| {
        (length == original.len() as u64).then(|| Arc::new(original.clone()) as SharedFontBytes)
    })
    .expect("read the file before changing its length");
    assert!(mapped.is_immutable_mapping());

    std::fs::write(&path, b"truncated-font")?;
    let owned = load_snapshot(&path, &mut |_| None).expect("read the changed file");
    assert!(!owned.is_immutable_mapping());
    assert_eq!(owned.as_ref().as_ref(), b"truncated-font");
    assert_ne!(owned.cache_key(), mapped.cache_key());
    Ok(())
}

#[cfg(unix)]
#[test]
fn font_snapshot_accepts_a_symlink_with_a_distinct_path_cache() -> std::io::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = resource_copy(&directory)?;
    let link = directory.path().join("font-link.ttf");
    std::os::unix::fs::symlink(&path, &link)?;
    let bytes = std::fs::read(&path)?;

    let direct = load_snapshot(&path, &mut |_| {
        Some(Arc::new(bytes.clone()) as SharedFontBytes)
    })
    .expect("read through the direct file name");
    let linked = load_snapshot(&link, &mut |_| {
        Some(Arc::new(bytes.clone()) as SharedFontBytes)
    })
    .expect("read through the symbolic link");
    assert!(direct.is_immutable_mapping());
    assert!(linked.is_immutable_mapping());
    assert_eq!(direct.cache_key(), linked.cache_key());
    assert_eq!(linked.as_ref().as_ref(), bytes.as_slice());
    Ok(())
}
