use std::sync::atomic::AtomicBool;
use std::time::Instant;
use crate::{ClassificationRequest, ModelHost, ModelPackageDescriptor};
use super::{AfterLoad, BenchPlan, ModelBenchReport, run};

/// Loads the package `descriptor` through the host (the timed load), passing
/// `judge_template_sha256` as the judge template digest, or `None` for a non-judge
/// package; then classifies `requests` one per call.
pub fn classifier(host: &ModelHost, descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>,
                  requests: &[ClassificationRequest], plan: BenchPlan, now: &dyn Fn() -> Instant, after_load: AfterLoad<'_>)
                  -> ModelBenchReport {
    let package = descriptor.package_id.as_str();
    run(package, "classifier", requests.len(), plan, host, now, after_load,
        &mut || host.load_backend(descriptor, judge_template_sha256).map_err(|e| e.to_string()),
        &mut |index| match host.with_backend(package, |backend| backend.classify(&requests[index], &AtomicBool::new(false))) {
            Some(Ok(_)) => Ok(()),
            Some(Err(failure)) => Err(format!("{failure:?}")),
            None => Err(format!("{package}: not loaded")),
        })
}
