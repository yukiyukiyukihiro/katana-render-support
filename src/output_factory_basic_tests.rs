use super::{input, mermaid_runtime, output, plantuml_runtime, raw_string};
use crate::legacy::DiagramResult;
use katana_render_contract::RenderOutput;

#[test]
fn output_factory_maps_svg_dimensions_to_public_output() {
    let input = input();
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"></svg>"#;
    let output = output(
        &input,
        DiagramResult::Ok(svg.to_string()),
        mermaid_runtime(),
    );

    assert!(matches!(output, Ok(it) if it.width == 20.0 && it.view_box.is_empty()));
}

#[test]
fn output_factory_maps_runtime_checksum_to_public_output() {
    let input = input();
    let runtime = mermaid_runtime();
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"></svg>"#;
    let output = output(&input, DiagramResult::Ok(svg.to_string()), runtime);

    assert!(matches!(
        output,
        Ok(it) if it.runtime.version == runtime.version
            && it.runtime.checksum.as_deref() == Some(runtime.checksum)
    ));
}

#[test]
fn output_factory_maps_error_and_unexpected_outputs() {
    let input = input();
    let runtime = mermaid_runtime();
    let runtime_error = output(
        &input,
        DiagramResult::Err {
            source: input.source.clone(),
            error: "boom".to_string(),
        },
        runtime,
    );
    let unexpected = output(&input, DiagramResult::OkPng(vec![1, 2, 3]), runtime);

    assert!(runtime_error.is_err());
    assert!(unexpected.is_err());
}

#[test]
fn output_factory_maps_raw_code_fallback_to_diagnostics() {
    let input = input();
    let output = output(
        &input,
        DiagramResult::RawCode {
            source: "@startuml\n@enduml".to_string(),
            warning: "warning[plantuml-runtime-unavailable]: install JDK".to_string(),
        },
        plantuml_runtime(),
    );

    assert!(matches!(
        output,
        Ok(it) if it.svg.starts_with("```plantuml")
            && it.diagnostics.warnings[0].contains("plantuml-runtime-unavailable")
    ));
}

#[test]
fn raw_outputs_preserve_format_diagnostics_and_fingerprint() -> Result<(), String> {
    let input = input();
    let runtime = plantuml_runtime();
    let raw_string = raw_string(&input, "source\n".to_string(), "error".to_string(), runtime);
    let raw_code = output(
        &input,
        DiagramResult::RawCode {
            source: "source\n".to_string(),
            warning: "warning".to_string(),
        },
        runtime,
    )
    .map_err(|error| error.to_string())?;

    assert_eq!(raw_string.svg, "source\n");
    assert_eq!(raw_code.svg, "```plantuml\nsource\n```");
    assert_eq!(raw_string.diagnostics.errors, ["error"]);
    assert!(raw_string.diagnostics.warnings.is_empty());
    assert_eq!(raw_code.diagnostics.warnings, ["warning"]);
    assert!(raw_code.diagnostics.errors.is_empty());
    assert_raw_metadata_matches(&raw_string, &raw_code);
    Ok(())
}

fn assert_raw_metadata_matches(raw_string: &RenderOutput, raw_code: &RenderOutput) {
    assert_ne!(raw_string.cache_fingerprint, raw_code.cache_fingerprint);
    assert_eq!((raw_string.width, raw_string.height), (0.0, 0.0));
    assert_eq!((raw_code.width, raw_code.height), (0.0, 0.0));
    assert!(raw_string.view_box.is_empty() && raw_code.view_box.is_empty());
    assert_eq!(raw_string.runtime.checksum, raw_code.runtime.checksum);
    assert_eq!(raw_string.profile.id, raw_code.profile.id);
}
