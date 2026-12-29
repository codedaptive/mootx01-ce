//! `impl Workload`: parse a kind's inputs, build its host, and run it.

use corpus_kit_providers::hosting;
use fact_extraction_kit_providers::tiny_extraction_bench;
use model_runtime_kit::{model_bench, ModelHost, ModelHostLoaders, ModelPackageDescriptor, RuntimeFailure};

use super::bench_options::BenchOptions;
use super::classification::classification;
use super::register_product_backends::register_product_backends;
use super::workload::Workload;

impl Workload {
    pub(super) fn parse(options: &BenchOptions, lines: Vec<String>) -> Result<Self, String> {
        match options.kind.as_str() {
            "encoder" => Ok(Self::Encoder(lines)),
            "pair" => Ok(Self::Pair(lines.iter().map(|line| line.split_once('\t').map(|(q, p)| (q.to_string(), p.to_string()))
                .ok_or_else(|| "a pair line is query<TAB>passage".to_string())).collect::<Result<_, _>>()?)),
            "classifier" => {
                let bytes = std::fs::read(&options.model).map_err(|e| format!("{}: {e}", options.model.display()))?;
                Self::classifier(&bytes, &lines)
            }
            "nuextract" if !options.nuextract.is_empty() => {
                fact_extraction_kit_providers::worker_command::check_arguments(options.nuextract.iter().cloned())?;
                Ok(Self::Nuextract(lines))
            }
            "nuextract" => Err("nuextract takes the NuExtract engine's options after --".into()),
            other => Err(format!("--kind is encoder, pair, classifier or nuextract, not {other:?}")),
        }
    }

    pub(super) fn classifier(descriptor: &[u8], lines: &[String]) -> Result<Self, String> {
        Ok(Self::Classifier(ModelPackageDescriptor::decode_json(descriptor).ok(),
            lines.iter().map(|line| classification(line)).collect::<Result<_, _>>()?))
    }

    /// The host this workload's model loads in, through the kits' loaders.
    pub(super) fn host(&self, options: &BenchOptions) -> ModelHost {
        let mut loaders = ModelHostLoaders::default();
        match self {
            Self::Encoder(_) => {
                loaders.span_encoders.insert(hosting::SPAN_ENCODER_MODEL_ID.into(), hosting::span_encoder_loader(options.model.clone()));
            }
            Self::Pair(_) => {
                loaders.pair_scorers.insert(hosting::PAIR_SCORER_MODEL_ID.into(), hosting::pair_scorer_loader(options.model.clone()));
            }
            Self::Classifier(..) => register_product_backends(&mut loaders),
            Self::Nuextract(_) => {}
        }
        ModelHost::new(loaders)
    }

    pub(super) fn run(&self, host: &ModelHost, options: &BenchOptions, plan: model_bench::BenchPlan,
           after_load: model_bench::AfterLoad<'_>) -> model_bench::ModelBenchReport {
        let now = std::time::Instant::now;
        match self {
            Self::Encoder(texts) => model_bench::encoder(host, hosting::SPAN_ENCODER_MODEL_ID, texts, plan, &now, after_load),
            Self::Pair(pairs) => model_bench::pair(host, hosting::PAIR_SCORER_MODEL_ID, pairs, plan, &now, after_load),
            Self::Classifier(None, requests) => model_bench::run(&options.model.display().to_string(), "classifier", requests.len(),
                plan, host, &now, after_load, &mut || Err(RuntimeFailure::UnsupportedPackage.to_string()), &mut |_| Ok(())),
            Self::Classifier(Some(descriptor), requests) => model_bench::classifier(host, descriptor, None, requests, plan, &now, after_load),
            Self::Nuextract(prompts) => tiny_extraction_bench::bench_extraction(host, &options.nuextract, prompts, plan, &now, after_load),
        }
    }
}

#[cfg(test)]
#[path = "bench_descriptor_tests.rs"]
mod tests;
