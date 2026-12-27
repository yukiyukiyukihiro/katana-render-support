use super::RuntimeAsset;
use std::sync::Arc;

const PARALLEL_MATERIALIZE_THREADS: usize = 8;
type StaticAsset = RuntimeAsset<fn() -> Result<&'static [u8], String>>;

fn asset() -> StaticAsset {
    RuntimeAsset::new("test-runtime", "1.2.3", "asset.bin", || Ok(b"asset-bytes"))
}

fn test_path(name: &str) -> std::path::PathBuf {
    let slug = name.replace(['.', '/'], "-");
    std::env::temp_dir()
        .join(format!(
            "kdr-runtime-asset-materialization-{}-{slug}",
            std::process::id()
        ))
        .join(name)
}

fn remove_parent(path: &std::path::Path) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::remove_dir_all(parent);
    }
}

#[path = "runtime_asset_materialization_basic_tests.rs"]
mod basic;
#[path = "runtime_asset_materialization_failure_tests.rs"]
mod failure;
