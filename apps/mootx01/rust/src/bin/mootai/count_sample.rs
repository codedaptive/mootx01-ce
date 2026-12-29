//! `count_sample`: the engine marks in a `sample` report's call graph.

use model_runtime_kit::model_bench;

use super::bench_constants::{GPU_MARKS, NEURAL_ENGINE_MARKS};

/// The marks in a `sample` report's call graph only: the summary sections and
/// the "Binary Images" list after it name the engine's frameworks whether they
/// ran or not.
pub(super) fn count_sample(text: &str) -> model_bench::ModelBenchStackSample {
    let graph: Vec<&str> = text.lines().skip_while(|line| !line.starts_with("Call graph:")).skip(1)
        .take_while(|line| !line.starts_with("Total number in stack") && !line.starts_with("Binary Images:")).collect();
    let count = |marks: &[&str]| graph.iter().filter(|line| marks.iter().any(|mark| line.contains(mark))).count();
    model_bench::ModelBenchStackSample { neural_engine_frames: count(&NEURAL_ENGINE_MARKS), gpu_frames: count(&GPU_MARKS) }
}

#[cfg(test)]
#[path = "count_sample_tests.rs"]
mod tests;
