use std::path::Path;

use model_runtime_kit::compile_ahead::compile_model;
use model_runtime_kit::{ModelComputeUnit, ModelHostLoaders};
use mootx01_cli::commands::required_models::RequiredEncoder;

use super::compile::say;
use super::compile_line::{announce_line, unit_line};
use super::loaders::loaders;
use super::options::Options;

pub(super) fn encoder_loaders(encoder: RequiredEncoder, directory: &Path) -> ModelHostLoaders {
    let directory = Some(directory.to_path_buf());
    loaders(&match encoder {
        RequiredEncoder::SpanEncoder => Options { span_encoder: directory, ..Options::default() },
        RequiredEncoder::MiniLmSpanEncoder => Options { minilm_span_encoder: directory, ..Options::default() },
        RequiredEncoder::PairScorer => Options { pair_scorer: directory, ..Options::default() },
    })
}

pub(super) fn compile_encoder(model: &str, encoder: RequiredEncoder, directory: &Path, units: &[ModelComputeUnit]) {
    let compiled = compile_model(model, &encoder_loaders(encoder, directory), units,
        |model, unit| say(&announce_line(model, unit)));
    for unit in units.iter().filter_map(|unit| compiled.iter().find(|done| done.unit == *unit)) {
        say(&unit_line(&unit.model, unit.unit, &unit.outcome));
    }
}

#[cfg(test)]
#[path = "compile_encoder_tests.rs"]
mod tests;
