use model_runtime_kit::compile_ahead::CompileOutcome;
use model_runtime_kit::ModelComputeUnit;

pub(super) fn announce_line(model: &str, unit: ModelComputeUnit) -> String {
    format!("compiling {model} on {}", unit.as_str())
}

pub(super) fn unit_line(model: &str, unit: ModelComputeUnit, outcome: &CompileOutcome) -> String {
    let outcome = match outcome {
        CompileOutcome::Compiled => "compiled".to_string(),
        CompileOutcome::AlreadyCompiled => "already compiled".to_string(),
        CompileOutcome::NothingToCompile => "nothing to compile".to_string(),
        CompileOutcome::BarredByEngineRefusal => "barred by an engine refusal".to_string(),
        CompileOutcome::Failed(reason) => format!("failed, {reason}"),
    };
    format!("{model} on {}: {outcome}", unit.as_str())
}

#[cfg(test)]
#[path = "compile_line_tests.rs"]
mod tests;
