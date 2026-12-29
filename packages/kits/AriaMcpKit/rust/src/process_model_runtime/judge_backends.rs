/// The judge packages the activation validated, by descriptor package id
/// (`arctic_selector_runtime::judged`). The registry looks up by package id
/// alone, so the in-process factory checks the descriptor's identity through
/// ModelRuntimeKit's `validate_identity` before it builds a judge backend from
/// the package's loader. The child route sends the template digest the package
/// was validated against (`judge_template_sha256`), and the child checks the
/// descriptor's identity. Neither the factory nor the route reads the package's
/// files itself: the loader and the child do.
pub(crate) static JUDGE_BACKENDS:fact_extraction_kit_providers::fact_judge_runtime::FactJudgeBackendRegistry=
    fact_extraction_kit_providers::fact_judge_runtime::FactJudgeBackendRegistry::new();
