use super::DiagramColorPreset;
use crate::baseline_test_support::mode_guard;
use katana_render_contract::{
    DiagramKind, RenderConfig, RenderContext, RenderInput, RenderPolicy, RenderThemeMode,
    RenderThemeSnapshot,
};
#[test]
fn light_and_dark_presets_keep_katana_theme_names() {
    assert_eq!(DiagramColorPreset::dark().mermaid_theme, "dark");
    assert_eq!(DiagramColorPreset::light().mermaid_theme, "default");
}

#[test]
fn hex_luminance_accepts_six_digit_colors() {
    assert!(DiagramColorPreset::relative_luminance("#ffffff").is_some_and(|it| it > 0.9));
    assert_eq!(DiagramColorPreset::parse_hex_rgb("ffffff"), None);
    assert_eq!(DiagramColorPreset::parse_hex_rgb("#fff"), None);
    assert_eq!(DiagramColorPreset::parse_hex_rgb("#xxffff"), None);
    assert_eq!(DiagramColorPreset::parse_hex_rgb("#💥a"), None);
    assert_eq!(DiagramColorPreset::parse_hex_rgb("#💥ab"), None);
    assert_eq!(DiagramColorPreset::relative_luminance("#💥ab"), None);
}

#[test]
fn current_tracks_dark_mode_and_default_font_lists_are_populated() {
    let _guard = mode_guard();
    DiagramColorPreset::set_dark_mode(true);
    assert_eq!(DiagramColorPreset::current().mermaid_theme, "dark");
    DiagramColorPreset::set_dark_mode(false);
    assert_eq!(DiagramColorPreset::current().mermaid_theme, "default");
    assert!(!DiagramColorPreset::default_proportional_fonts().is_empty());
    assert!(!DiagramColorPreset::default_monospace_fonts().is_empty());
    assert!(!DiagramColorPreset::default_emoji_fonts().is_empty());
}

#[test]
fn for_render_input_prefers_render_input_theme_over_global_state() {
    let _guard = mode_guard();
    DiagramColorPreset::set_dark_mode(true);
    let preset = DiagramColorPreset::for_render_input(&input(Some(light_snapshot())));

    assert!(!preset.dark_mode);
    assert_eq!(preset.mermaid_theme, "default");
    assert_eq!(preset.text, "#333333");
}

#[test]
fn for_render_input_falls_back_to_global_state() {
    let _guard = mode_guard();
    DiagramColorPreset::set_dark_mode(true);
    let preset = DiagramColorPreset::for_render_input(&input(None));

    assert!(preset.dark_mode);
    assert_eq!(preset.mermaid_theme, "dark");
}

#[test]
fn mode_guard_accepts_poisoned_lock() {
    let poison = std::panic::catch_unwind(|| {
        let _guard = mode_guard();
        std::panic::resume_unwind(Box::new("poison mode guard"));
    });

    assert!(poison.is_err());
    let _guard = mode_guard();
}

fn input(theme: Option<RenderThemeSnapshot>) -> RenderInput {
    RenderInput {
        kind: DiagramKind::Mermaid,
        source: "graph TD; A-->B".to_string(),
        config: RenderConfig::default(),
        policy: RenderPolicy::default(),
        context: RenderContext {
            theme_fingerprint: None,
            document_id: None,
            theme,
        },
    }
}

fn light_snapshot() -> RenderThemeSnapshot {
    RenderThemeSnapshot {
        mode: RenderThemeMode::Light,
        background: "transparent".to_string(),
        text: "#333333".to_string(),
        fill: "#fff2cc".to_string(),
        stroke: "#d6b656".to_string(),
        arrow: "#555555".to_string(),
        drawio_label_color: "#333333".to_string(),
        mermaid_theme: "default".to_string(),
        plantuml_class_bg: "#FEFECE".to_string(),
        plantuml_note_bg: "#FBFB77".to_string(),
        plantuml_note_text: "#333333".to_string(),
        syntax_theme_dark: "base16-ocean.dark".to_string(),
        syntax_theme_light: "InspiredGitHub".to_string(),
        preview_text: "#333333".to_string(),
    }
}
