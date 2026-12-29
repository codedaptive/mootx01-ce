use super::*;

pub(crate) fn run_retrain_model(work: RetrainWork) -> RetrainRan {
    let RetrainWork { corpus, open, budget, span, observer, now } = work;
    let progress = std::cell::RefCell::new(None);
    let outcome = crate::brain::bounded_retraining::reindex_with_budget_reporting(&corpus, now, &budget, &|report| {
        if let Some(observer) = &observer {
            observer(report);
        }
        progress.replace(Some(report.clone()));
    });
    let provider_train = if outcome.is_ok() {
        run_provider_training(&corpus, &open, now).map(|_| ())
    } else {
        Ok(())
    };
    RetrainRan { span, outcome, provider_train, progress: progress.into_inner() }
}
