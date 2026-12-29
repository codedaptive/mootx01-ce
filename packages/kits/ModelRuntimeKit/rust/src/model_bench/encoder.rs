use std::time::Instant;
use crate::{HostedTextKind, ModelHost};
use super::{AfterLoad, BenchPlan, ModelBenchReport, run};

/// Span encoder `model` over `texts`, one text per call (`span` entry).
pub fn encoder(host: &ModelHost, model: &str, texts: &[String], plan: BenchPlan, now: &dyn Fn() -> Instant,
               after_load: AfterLoad<'_>) -> ModelBenchReport {
    let call = |index: usize| host.encode(model, HostedTextKind::Span, std::slice::from_ref(&texts[index])).map(|_| ()).map_err(|e| e.to_string());
    run(model, "encoder", texts.len(), plan, host, now, after_load, &mut || call(0), &mut |index| call(index))
}
