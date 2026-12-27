use super::super::CacheFingerprintOps;
use super::fixtures::{fingerprint, input, input_with_theme, theme_snapshot};
use crate::baseline_test_support::mode_guard;
use crate::color_preset::DiagramColorPreset;
use katana_render_contract::RenderThemeMode;

#[test]
fn render_fingerprint_changes_with_theme_context() {
    let default = fingerprint(&input(None), "runtime", "checksum");
    let themed = fingerprint(&input(Some("theme-a")), "runtime", "checksum");

    assert_ne!(default, themed);
}

#[test]
fn resource_fingerprint_keeps_base_without_digest() {
    assert_eq!(
        CacheFingerprintOps::with_resource("base".to_string(), None),
        "base"
    );
    assert_ne!(
        CacheFingerprintOps::with_resource("base".to_string(), Some("digest")),
        "base"
    );
}

#[test]
fn render_fingerprint_changes_with_current_theme() {
    let _guard = mode_guard();
    let original = DiagramColorPreset::is_dark_mode();
    DiagramColorPreset::set_dark_mode(false);
    let light = fingerprint(&input(None), "runtime", "checksum");
    DiagramColorPreset::set_dark_mode(true);
    let dark = fingerprint(&input(None), "runtime", "checksum");
    DiagramColorPreset::set_dark_mode(original);

    assert_ne!(light, dark);
}

#[test]
fn render_fingerprint_changes_with_render_input_theme() {
    let light = fingerprint(
        &input_with_theme(Some(theme_snapshot(RenderThemeMode::Light))),
        "runtime",
        "checksum",
    );
    let dark = fingerprint(
        &input_with_theme(Some(theme_snapshot(RenderThemeMode::Dark))),
        "runtime",
        "checksum",
    );

    assert_ne!(light, dark);
}

#[test]
fn render_input_theme_ignores_global_state_for_fingerprint() {
    let _guard = mode_guard();
    DiagramColorPreset::set_dark_mode(false);
    let light_global = fingerprint(
        &input_with_theme(Some(theme_snapshot(RenderThemeMode::Light))),
        "runtime",
        "checksum",
    );
    DiagramColorPreset::set_dark_mode(true);
    let dark_global = fingerprint(
        &input_with_theme(Some(theme_snapshot(RenderThemeMode::Light))),
        "runtime",
        "checksum",
    );

    assert_eq!(light_global, dark_global);
}
