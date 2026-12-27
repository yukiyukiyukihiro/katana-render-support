use super::super::CacheFingerprintOps;
use crate::baseline_test_support::{PACKAGE_VERSION, RUNTIME_BUNDLES_CHECKSUM};
use crate::color_preset::DiagramColorPreset;
use katana_render_contract::{
    DiagramKind, RenderConfig, RenderContext, RenderInput, RenderPolicy, RenderThemeMode,
    RenderThemeSnapshot,
};
pub(super) fn fingerprint(
    input: &RenderInput,
    runtime_version: &str,
    runtime_checksum: &str,
) -> String {
    CacheFingerprintOps::render(
        input,
        runtime_version,
        runtime_checksum,
        PACKAGE_VERSION,
        RUNTIME_BUNDLES_CHECKSUM,
    )
}

pub(super) fn input(theme_fingerprint: Option<&str>) -> RenderInput {
    RenderInput {
        kind: DiagramKind::Mermaid,
        source: "graph TD; A-->B".to_string(),
        config: RenderConfig::default(),
        policy: RenderPolicy::default(),
        context: RenderContext {
            theme_fingerprint: theme_fingerprint.map(ToString::to_string),
            document_id: None,
            theme: None,
        },
    }
}

pub(super) fn input_with_theme(theme: Option<RenderThemeSnapshot>) -> RenderInput {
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

pub(super) fn input_with_vendor_config(theme: Option<&str>) -> RenderInput {
    let vendor_config = theme.map_or(serde_json::Value::Null, |theme| {
        serde_json::json!({
            "plantuml_theme": theme,
        })
    });
    RenderInput {
        kind: DiagramKind::PlantUml,
        source: "@startuml\nclass A\n@enduml".to_string(),
        config: RenderConfig { vendor_config },
        policy: RenderPolicy::default(),
        context: RenderContext {
            theme_fingerprint: None,
            document_id: None,
            theme: None,
        },
    }
}

pub(super) fn input_with_plantuml_cache_dir(cache_dir: &str) -> RenderInput {
    RenderInput {
        kind: DiagramKind::PlantUml,
        source: "@startuml\nclass A\n@enduml".to_string(),
        config: RenderConfig {
            vendor_config: serde_json::json!({
                "plantuml_cache_dir": cache_dir,
            }),
        },
        policy: RenderPolicy::default(),
        context: RenderContext {
            theme_fingerprint: None,
            document_id: None,
            theme: None,
        },
    }
}

pub(super) fn theme_snapshot(mode: RenderThemeMode) -> RenderThemeSnapshot {
    let preset = match mode {
        RenderThemeMode::Light => DiagramColorPreset::light(),
        RenderThemeMode::Dark => DiagramColorPreset::dark(),
    };
    RenderThemeSnapshot {
        mode,
        background: preset.background.to_string(),
        text: preset.text.to_string(),
        fill: preset.fill.to_string(),
        stroke: preset.stroke.to_string(),
        arrow: preset.arrow.to_string(),
        drawio_label_color: preset.drawio_label_color.to_string(),
        mermaid_theme: preset.mermaid_theme.to_string(),
        plantuml_class_bg: preset.plantuml_class_bg.to_string(),
        plantuml_note_bg: preset.plantuml_note_bg.to_string(),
        plantuml_note_text: preset.plantuml_note_text.to_string(),
        syntax_theme_dark: preset.syntax_theme_dark.to_string(),
        syntax_theme_light: preset.syntax_theme_light.to_string(),
        preview_text: preset.preview_text.to_string(),
    }
}
