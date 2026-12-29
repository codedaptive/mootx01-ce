// Over 150 lines: `extract_entries` is one staged pass over the record (selector passes, Tiny entries,
// judge scores, budget and coverage) and splitting it would be a logic change.
use fact_extraction_kit::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use super::stage::Stage;
use super::{SelectedTinyFactExtractor, BELOW_JEV_CUT_REASON};

impl SelectedTinyFactExtractor {
    /// The shaped result. A candidate found again by a later entry is stored
    /// once, with its first entry's confidences. Swift:
    /// `SelectedTinyFactExtractor.extractShaped`.
    ///
    /// Each routed entry is one Tiny call on its span, in send order. An entry whose
    /// output is not complete JSON, or whose generation fails as a subdivision
    /// request, is refused as `<template>:incomplete_output`
    /// and one whose output is not that template's single key holding a list
    /// as `<template>:wrong_key`; the other entries continue. The source's fact
    /// budget is checked once, over everything the source stored.
    ///
    /// With `stage` (a prefetch pass), that stage's model runs and keeps its
    /// answers, the stages before it come only from what was kept (a record or
    /// entry without them is skipped), the stages after it do not run, and
    /// the result is `None`.
    pub(super) fn extract_entries(
        &self,
        r: &ShapedFactRequest,
        stage: Option<Stage>,
    ) -> Result<Option<ShapedFactResult>, FactExtractionError> {
        if r.request.maximum_facts == 0
            || r.request.maximum_facts > self.spec.maximum_facts_per_source
            || r.work_budget.maximum_facts == 0
            || r.work_budget.maximum_chunks == 0
            || r.work_budget.maximum_input_tokens == 0
        {
            return Err(FactExtractionError::InvalidRequest(
                "invalid selected Tiny budget".into(),
            ));
        }
        let spans = self.selector.split(&r.request.source_text, self.selector.span_budget())?;
        if spans.len() > r.work_budget.maximum_chunks {
            return Err(FactExtractionError::NeedsSubdivision(
                "selector span budget exceeded".into(),
            ));
        }
        let context = r
            .source_context
            .as_deref()
            .and_then(|s| serde_json::from_str::<BTreeMap<String, String>>(s).ok());
        let date = context
            .as_ref()
            .and_then(|c| c.get("conversation_date"))
            .map(String::as_str);
        let speaker = context
            .as_ref()
            .and_then(|c| c.get("speaker"))
            .map(String::as_str)
            .or(r.attribution.as_deref());
        let chars = r.request.source_text.chars().collect::<Vec<_>>();
        let deadline_passed = || {
            r.work_budget.deadline_unix_milliseconds.is_some_and(|end| {
                end < 0
                    || SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() >= end as u128
            })
        };
        let mut next = 0;
        let mut accepted = Vec::new();
        let mut rejected = Vec::new();
        let mut seen = BTreeSet::new();
        for span in &spans {
            if span.start_scalar != next
                || span.end_scalar <= span.start_scalar
                || span.end_scalar > chars.len()
                || chars[span.start_scalar..span.end_scalar]
                    .iter()
                    .collect::<String>()
                    != span.text
            {
                return Err(FactExtractionError::InvalidRequest(
                    "selector spans are not exact source partitions".into(),
                ));
            }
            next = span.end_scalar;
        }
        if next != chars.len() {
            return Err(FactExtractionError::InvalidRequest("selector omitted source text".into()));
        }
        let texts: Vec<String> = spans.iter().map(|span| span.text.clone()).collect();
        // Each span length-prefixed, so no two span lists share a key (span text may hold any character).
        let record: String = texts.iter().map(|text| format!("{}:{text}", text.len())).collect();
        let mut passes = Vec::new();
        let mut finder_seconds = 0.0;
        for pass in 0..self.selector.find_passes() {
            if matches!(stage, Some(Stage::Find(current)) if pass > current) {
                break;
            }
            match self.stages.pass(pass, &record) {
                Some((kept, seconds)) => { passes.push(kept); finder_seconds += seconds; }
                None if stage.is_none() || stage == Some(Stage::Find(pass)) => {
                    let started = Instant::now();
                    let value = self.selector.find_pass(pass, &texts)?;
                    let seconds = started.elapsed().as_secs_f64();
                    self.observe(FactExtractionObservation::ModelCall { stage: FactExtractionStage::Find, seconds });
                    self.stages.keep_pass(pass, &record, &value, seconds);
                    passes.push(value);
                    finder_seconds += seconds;
                }
                None => return Ok(None),
            }
        }
        if matches!(stage, Some(Stage::Find(_))) {
            return Ok(None);
        }
        let explained = self.selector.route_explained(&texts, &passes)?;
        let routed = &explained.entries;
        // The route is the selector's contract; one that repeats an entry on a span, names no
        // span of the record or carries a non-probability is refused rather than generated twice or trusted.
        let distinct: BTreeSet<(usize, FactTemplateSelection)> =
            routed.iter().map(|entry| (entry.span, entry.finding.selection())).collect();
        if distinct.len() != routed.len()
            || !routed.iter().all(|entry| {
                entry.span < spans.len()
                    && entry.finding.confidence.is_finite()
                    && (0.0..=1.0).contains(&entry.finding.confidence)
            })
        {
            return Err(FactExtractionError::InvalidRequest("selector list contract mismatch".into()));
        }
        if stage.is_none() {
            self.observe(FactExtractionObservation::Record {
                source_id: r.request.source_id.clone(),
                spans: spans.clone(),
                route: explained.clone(),
                finder_seconds,
            });
        }
        for entry in routed {
            let (index, span, finding) = (entry.span, &spans[entry.span], &entry.finding);
            if deadline_passed() {
                return Err(FactExtractionError::TimedOut("selected Tiny deadline".into()));
            }
            let selection = finding.selection();
            let prompt = Self::render(&self.library, &selection, &span.text)?;
            // Both engines report an output that ended (or stopped) before its
            // JSON closed, and a prompt with no room left for one, as a
            // subdivision request; through the runtime manager it arrives as
            // `NeedsSubdivision` from `RequestLimitExceeded`. That is this entry's
            // incomplete output. Every other error, including a malformed worker
            // response (a protocol or transport fault), fails the source.
            let generation_key = format!("{prompt}\u{0}{}", r.work_budget.maximum_input_tokens);
            let (raw, generation_seconds) = match self.stages.generation(&generation_key) {
                Some(kept) => kept,
                None if stage.is_none() || stage == Some(Stage::Generate) => {
                    let started = Instant::now();
                    let raw = match (self.generate)(&prompt, &r.work_budget) {
                        Ok(raw) => Some(raw),
                        Err(FactExtractionError::NeedsSubdivision(_)) => None,
                        Err(error) => return Err(error),
                    };
                    let seconds = started.elapsed().as_secs_f64();
                    self.observe(FactExtractionObservation::ModelCall { stage: FactExtractionStage::Generate, seconds });
                    self.stages.keep_generation(&generation_key, raw.clone(), seconds);
                    (raw, seconds)
                }
                None => continue,
            };
            if stage == Some(Stage::Generate) { continue; }
            if deadline_passed() {
                return Err(FactExtractionError::TimedOut("selected Tiny deadline".into()));
            }
            let Some(raw) = raw else {
                let refusal = format!("{}:incomplete_output", selection.key());
                // The judge prefetch stage walks here too; only the extraction reports.
                if stage.is_none() {
                    self.observe(FactExtractionObservation::Generation {
                        source_id: r.request.source_id.clone(), span: index, selection: selection.clone(),
                        prompt: prompt.clone(), raw: None, seconds: generation_seconds, accepted: Vec::new(),
                        refusals: vec![refusal.clone()],
                    });
                }
                rejected.push(refusal);
                continue;
            };
            let (items, errors) = self.parse(
                &raw,
                &selection,
                &span.text,
                date,
                speaker,
                &format!("{}#{index}", r.request.source_id),
            )?;
            if stage.is_none() && self.observer.is_some() {
                self.observe(FactExtractionObservation::Generation {
                    source_id: r.request.source_id.clone(), span: index, selection: selection.clone(),
                    prompt: prompt.clone(), raw: Some(raw.clone()), seconds: generation_seconds,
                    accepted: items.iter().map(|item| FactParsedRow {
                        fields: item.canonical_value.template_payload.as_ref().unwrap().fields.clone(),
                        evidence: item.candidate.evidence_quote.clone(),
                    }).collect(),
                    refusals: errors.clone(),
                });
            }
            for item in items {
                let payload = item.canonical_value.template_payload.as_ref().unwrap();
                // Identity excludes span provenance, but includes every extracted
                // field and selected variant.
                let identity = (
                    payload.template.clone(),
                    payload.variant.clone(),
                    payload
                        .fields
                        .iter()
                        .map(|(k, v)| (k.clone(), template_normalized(v)))
                        .collect::<BTreeMap<_, _>>(),
                );
                if seen.contains(&identity) {
                    continue;
                }
                // Only a candidate that will be stored is scored, so a repeat from a
                // later span is never sent to the judge.
                let (confidence, judge_source) = match &self.judge {
                    Some(judge) => {
                        // The verdict's key: the judge runtime's request text, then the source's
                        // access posture, which decides whether the Jev judge may see it.
                        let score_key = format!("{}\u{0}{}\u{0}{}\u{0}{}",
                            crate::fact_judge_runtime::Payload::text(&FactJudgeCandidate {
                                template: payload.template.clone(), variant: payload.variant.clone(), fields: payload.fields.clone() },
                                &span.text),
                            r.source_access.sensitivity, r.source_access.exportability, r.source_access.vault_class);
                        let (verdict, seconds) = match self.stages.score(&score_key) {
                            Some(kept) => kept,
                            None => {
                                let started = Instant::now();
                                let verdict = Self::judgment(judge.as_ref(), payload, &span.text, &r.source_access)?;
                                let seconds = started.elapsed().as_secs_f64();
                                self.observe(FactExtractionObservation::ModelCall { stage: FactExtractionStage::Judge, seconds });
                                self.stages.keep_score(&score_key, verdict, seconds);
                                (verdict, seconds)
                            }
                        };
                        // Jev decides against its template group's cut (`jev_cut`): at or above
                        // it the candidate is stored with p(true) as its confidence and the floor does
                        // not apply; below it the candidate is not stored.
                        let (value, source, keep) = match verdict {
                            FactJudgment::Local { confidence } => (confidence, FactJudgeSource::Local, true),
                            FactJudgment::Jev { p_true, cut } => (p_true, FactJudgeSource::Jev, p_true >= cut),
                            FactJudgment::Unjudged => (item.candidate.confidence, FactJudgeSource::Local, true),
                        };
                        if stage.is_none() {
                            self.observe(FactExtractionObservation::Judged {
                                source_id: r.request.source_id.clone(), span: index, selection: selection.clone(),
                                fields: payload.fields.clone(), confidence: value, seconds,
                            });
                        }
                        if !keep {
                            // In candidate order, before the span's parse refusals, as Swift appends it.
                            rejected.push(format!("{}:{BELOW_JEV_CUT_REASON}", payload.template));
                            continue;
                        }
                        (value, source)
                    }
                    None => (item.candidate.confidence, FactJudgeSource::Local),
                };
                seen.insert(identity);
                accepted.push(Self::scored(item, confidence, finding.confidence, judge_source));
            }
            rejected.extend(errors);
        }
        if stage.is_some() {
            return Ok(None);
        }
        if accepted.len() > r.work_budget.maximum_facts || accepted.len() > r.request.maximum_facts
        {
            return Err(FactExtractionError::NeedsSubdivision(
                "selected Tiny source fact budget exceeded".into(),
            ));
        }
        let ids = if r.shape_ids.is_empty() {
            FactShapeCatalog::SHAPES
                .iter()
                .map(|s| s.id.into())
                .collect::<Vec<_>>()
        } else {
            r.shape_ids.clone()
        };
        let outcome = if accepted.is_empty() {
            if rejected.is_empty() {
                ShapedFactOutcome::CompleteEmpty
            } else {
                ShapedFactOutcome::Rejected
            }
        } else {
            ShapedFactOutcome::CompleteWithResults
        };
        Ok(Some(ShapedFactResult {
            response: FactExtractionResponse {
                source_digest: r.request.source_digest.clone(),
                provider_id: self.spec.provider_id.clone(),
                model_id: self.spec.model_id.clone(),
                model_version: self.spec.model_version.clone(),
                schema_version: self.spec.schema_version.clone(),
                candidates: accepted.iter().map(|s| s.candidate.clone()).collect(),
            },
            canonical_candidates: accepted,
            coverage: FactShapeCoverage {
                requested_shape_ids: ids.clone(),
                covered_spans_by_shape: ids
                    .into_iter()
                    .map(|id| (id, r.request.eligible_source_spans.clone()))
                    .collect(),
                unsupported_shape_ids: vec![],
                unattempted_shape_ids: vec![],
                complete: true,
            },
            rejected_reasons: rejected,
            outcome,
            stop_reason: None,
        }))
    }
}
