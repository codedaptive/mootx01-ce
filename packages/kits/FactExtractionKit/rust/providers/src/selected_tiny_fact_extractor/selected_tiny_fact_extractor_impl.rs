use fact_extraction_kit::*;
use std::sync::Arc;

use super::stage_memo::StageMemo;

pub(super) type Generate = dyn Fn(&str, &FactWorkBudget) -> Result<String, FactExtractionError> + Send + Sync;
pub struct SelectedTinyFactExtractor {
    pub spec: FactExtractorModelSpec,
    pub execution_identity: Option<String>,
    pub library: FactTemplateLibrary,
    pub(super) selector: Arc<dyn FactTemplateSelector>,
    pub(super) generate: Arc<Generate>,
    /// The judge stage, or `None` when it is off: the local judge (the estate's
    /// `fact_extraction.judge` row, or the judge package's `default_switch`),
    /// or the Jev judge wrapping it when the estate turns Jev on
    /// (`replacing_judge`); `None` leaves every candidate at the parser's
    /// confidence 0.5.
    pub(super) judge: Option<Arc<dyn FactJudge>>,
    /// The judge package's `default_cut`, the floor GeniusLocusKit applies
    /// while the estate's `fact_confidence_floor` is unset; `None` without a
    /// judge or a declared cut.
    pub(super) default_confidence_floor: Option<f64>,
    /// Receives each source request's spans, route, generations, parses and
    /// judge scores, and each model call's seconds; `None` reports nothing.
    pub(super) observer: Option<Arc<dyn FactExtractionObserver>>,
    /// The stage answers a prefetch holds (`prefetch`).
    pub(super) stages: StageMemo,
}

impl SelectedTinyFactExtractor {
    pub fn new(
        spec: FactExtractorModelSpec,
        execution_identity: Option<String>,
        library: FactTemplateLibrary,
        selector: Arc<dyn FactTemplateSelector>,
        generate: Arc<Generate>,
    ) -> Self {
        Self {
            spec,
            execution_identity,
            library,
            selector,
            generate,
            judge: None,
            default_confidence_floor: None,
            observer: None,
            stages: StageMemo::default(),
        }
    }
    /// The same extractor with a judge stage and the judge package's
    /// `default_cut` (`default_confidence_floor`). The caller folds the judge
    /// package's identity into `execution_identity`.
    pub fn with_judge(mut self, judge: Arc<dyn FactJudge>, default_cut: Option<f64>) -> Self {
        self.judge = Some(judge);
        self.default_confidence_floor = default_cut;
        self
    }
    /// The judge stage, `None` while it is off.
    pub fn judge(&self) -> Option<Arc<dyn FactJudge>> { self.judge.clone() }
    /// The same extractor with `judge` as its judge stage, every other part
    /// kept: the default floor, the identity and the spec (the Jev judge
    /// decides per fact and records itself on each, so turning it on
    /// re-extracts nothing). The host wraps the local judge in `JevFactJudge`
    /// through it. Swift twin: `SelectedTinyFactExtractor.replacingJudge(_:)`.
    pub fn replacing_judge(mut self, judge: Arc<dyn FactJudge>) -> Self {
        self.judge = Some(judge);
        self
    }
    /// The same extractor reporting to `observer` (`FactExtractionObserver`).
    /// It changes nothing the extractor does.
    pub fn with_observer(mut self, observer: Arc<dyn FactExtractionObserver>) -> Self {
        self.observer = Some(observer);
        self
    }
    pub(super) fn observe(&self, observation: FactExtractionObservation) {
        if let Some(observer) = &self.observer { observer.observe(&observation); }
    }
}
