use corpus_kit::CorpusContentEngine;

use super::{run_provider_jobs_while_open, EstateOpenReader, ProviderTrainingStop};

pub(crate) fn run_provider_training(corpus: &CorpusContentEngine, open: &EstateOpenReader, now: i64)
    -> Result<usize, ProviderTrainingStop> {
    run_provider_jobs_while_open(|| open.is_open(), || corpus.run_provider_train_duty(now))
}
