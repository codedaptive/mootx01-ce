use corpus_kit::error::CorpusKitError;

use super::ProviderTrainingStop;

pub(crate) fn run_provider_jobs_while_open(
    is_open: impl Fn() -> bool,
    mut run_job: impl FnMut() -> Result<bool, CorpusKitError>,
) -> Result<usize, ProviderTrainingStop> {
    let mut jobs_run = 0;
    loop {
        if !is_open() {
            return Err(ProviderTrainingStop::NotOpen);
        }
        if !run_job().map_err(ProviderTrainingStop::Failed)? {
            return Ok(jobs_run);
        }
        jobs_run += 1;
    }
}
