use std::io::{stdout, Write};
use std::path::Path;

use model_runtime_kit::compile_ahead::{self, CompileOutcome};
use mootx01_cli::commands::required_models::RequiredEncoder;

use super::compile_descriptors::compile_descriptors;
use super::compile_encoder::compile_encoder;
use super::compile_line::{announce_line, unit_line};
use super::compile_options::CompileOptions;
use super::loaders::loaders;
use super::options::Options;

pub(super) fn compile(options: &CompileOptions) {
    let loaders = loaders(&Options::default());
    for directory in &options.packages {
        let name = leaf(directory);
        if let Some(encoder) = RequiredEncoder::of(&name) {
            compile_encoder(&name, encoder, directory, &options.units);
            continue;
        }
        match compile_descriptors(directory, options.selector.as_deref()) {
            Ok(descriptors) => for (descriptor, digest) in descriptors {
                let compiled = compile_ahead::compile(&descriptor, &loaders, &options.units, digest.as_deref(),
                    |model, unit| say(&announce_line(model, unit)));
                for unit in compiled { say(&unit_line(&unit.model, unit.unit, &unit.outcome)); }
            },
            Err(reason) => for &unit in &options.units {
                say(&unit_line(&name, unit, &CompileOutcome::Failed(reason.clone())));
            },
        }
    }
}

fn leaf(directory: &Path) -> String {
    directory.file_name().map_or_else(|| directory.display().to_string(), |name| name.to_string_lossy().into_owned())
}

pub(super) fn say(line: &str) {
    let mut out = stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

#[cfg(test)]
#[path = "compile_identity_tests.rs"]
mod tests;
