use super::fixtures::{
    fingerprint, input, input_with_plantuml_cache_dir, input_with_vendor_config,
};
use crate::baseline_test_support::mode_guard;

#[test]
fn mode_guard_accepts_poisoned_lock() {
    let poison = std::panic::catch_unwind(|| {
        let _guard = mode_guard();
        std::panic::resume_unwind(Box::new("poison mode guard"));
    });

    assert!(poison.is_err());
    let _guard = mode_guard();
}

#[test]
fn render_fingerprint_changes_with_runtime_checksum() {
    let checksum_a = fingerprint(&input(None), "runtime", "checksum-a");
    let checksum_b = fingerprint(&input(None), "runtime", "checksum-b");

    assert_ne!(checksum_a, checksum_b);
}

#[test]
fn render_fingerprint_changes_with_vendor_config() {
    let default = fingerprint(&input_with_vendor_config(None), "runtime", "checksum");
    let themed = fingerprint(
        &input_with_vendor_config(Some("cyborg")),
        "runtime",
        "checksum",
    );

    assert_ne!(default, themed);
}

#[test]
fn render_fingerprint_ignores_plantuml_cache_dir() {
    let _guard = mode_guard();
    let default = fingerprint(&input_with_vendor_config(None), "runtime", "checksum");
    let cache_dir = fingerprint(
        &input_with_plantuml_cache_dir("/tmp/kdr-plantuml-cache"),
        "runtime",
        "checksum",
    );

    assert_eq!(default, cache_dir);
}
