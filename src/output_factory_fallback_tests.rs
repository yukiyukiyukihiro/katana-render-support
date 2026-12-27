use super::{input, mermaid_runtime, output, plantuml_runtime};
use crate::baseline_test_support::mode_guard;
use crate::legacy::DiagramResult;
use katana_render_contract::{DiagramKind, RenderInput, RenderOutput};

#[test]
fn plantuml_warning_fingerprint_distinguishes_recovery_and_warning_changes() -> Result<(), String> {
    let _guard = mode_guard();
    let mut input = input();
    input.kind = DiagramKind::PlantUml;
    let runtime = plantuml_runtime();
    let first = plantuml_fallback(&input, "runtime unavailable")?;
    let repeated = plantuml_fallback(&input, "runtime unavailable")?;
    let changed = plantuml_fallback(&input, "JVM unavailable")?;
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"></svg>"#;
    let recovered = output(&input, DiagramResult::Ok(svg.to_string()), runtime)
        .map_err(|error| error.to_string())?;

    assert_eq!(first.cache_fingerprint, repeated.cache_fingerprint);
    assert_ne!(first.cache_fingerprint, changed.cache_fingerprint);
    assert_ne!(first.cache_fingerprint, recovered.cache_fingerprint);
    assert!(recovered.diagnostics.warnings.is_empty());
    Ok(())
}

fn plantuml_fallback(input: &RenderInput, warning: &str) -> Result<RenderOutput, String> {
    output(
        input,
        DiagramResult::RawCode {
            source: input.source.clone(),
            warning: warning.to_string(),
        },
        plantuml_runtime(),
    )
    .map_err(|error| error.to_string())
}

#[test]
fn output_factory_maps_not_installed_and_invalid_svg() {
    let input = input();
    let runtime = mermaid_runtime();
    let not_installed = output(
        &input,
        DiagramResult::NotInstalled {
            kind: "Mermaid".to_string(),
            download_url: "https://example.com/mermaid.js".to_string(),
            install_path: "missing.js".into(),
        },
        runtime,
    );
    let invalid_svg = output(&input, DiagramResult::Ok("<svg>".to_string()), runtime);

    assert!(not_installed.is_err());
    assert!(invalid_svg.is_err());
}
