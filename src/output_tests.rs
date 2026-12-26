use super::{RenderOutputFactory, RuntimeDescriptor};
use crate::baseline_test_support::{PACKAGE_VERSION, RUNTIME_BUNDLES_CHECKSUM};
use crate::legacy::DiagramResult;

use katana_render_contract::{
    DiagramKind, RenderConfig, RenderContext, RenderInput, RenderOutput, RenderPolicy,
};

#[path = "output_factory_basic_tests.rs"]
mod basic;
#[path = "output_factory_fallback_tests.rs"]
mod fallback;

fn input() -> RenderInput {
    RenderInput {
        kind: DiagramKind::Mermaid,
        source: "graph TD; A-->B".to_string(),
        config: RenderConfig::default(),
        policy: RenderPolicy::default(),
        context: RenderContext::default(),
    }
}

fn mermaid_runtime() -> RuntimeDescriptor {
    RuntimeDescriptor {
        name: "Mermaid.js",
        version: "12.3.0-krr.pr6823.1",
        checksum: "2c1ab92dfbd9149c5eec9c1f9c18999063b1721ad7868163ea3f4fe4e9231eaf",
        profile_id: "katana-mermaid",
    }
}

fn plantuml_runtime() -> RuntimeDescriptor {
    RuntimeDescriptor {
        name: "PlantUML",
        version: "1.2026.10",
        checksum: "fb9e2711a860400317106bcbeb37f57595e7d1803af3b9d7892241fa3d2bddb8",
        profile_id: "katana-plantuml-jvm",
    }
}

fn output(
    input: &RenderInput,
    result: DiagramResult,
    runtime: RuntimeDescriptor,
) -> Result<RenderOutput, katana_render_contract::RenderError> {
    RenderOutputFactory::from_diagram_result(
        input,
        result,
        runtime,
        PACKAGE_VERSION,
        RUNTIME_BUNDLES_CHECKSUM,
    )
}

fn raw_string(
    input: &RenderInput,
    source: String,
    error: String,
    runtime: RuntimeDescriptor,
) -> RenderOutput {
    RenderOutputFactory::from_raw_string(
        input,
        source,
        error,
        runtime,
        PACKAGE_VERSION,
        RUNTIME_BUNDLES_CHECKSUM,
    )
}
