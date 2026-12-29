use std::ops::Range;

use corpus_kit::encoder::SpanEncoder;
use synapsekit::vector_store::SpanVectorWrite;

use super::batch_call::{batch_call, BatchCall};
use super::encode_drawer::{encode_drawer, DrawerFailure};
use super::span_encode_groups::span_encode_groups;
use super::span_inputs::span_inputs;
use super::SpanEncodeFailureKind;
use crate::brain::foreground_gate::ForegroundGate;

pub(super) struct DrawerPlan<'a> {
    pub(super) drawer_id: &'a str,
    pub(super) content: &'a str,
    pub(super) bounds: Vec<(usize, usize)>,
    pub(super) range: Range<usize>,
}

#[derive(Default)]
pub(super) struct StagedSpanWrites<'a> {
    pub(super) writes: Vec<(SpanVectorWrite, &'a str)>,
    pub(super) failed: usize,
    pub(super) first_failure: Option<SpanEncodeFailureKind>,
    pub(super) gave_way: bool,
}

enum Flow {
    Next,
    Stop,
}

impl<'a> StagedSpanWrites<'a> {
    fn push(&mut self, encoder: &dyn SpanEncoder, plan: &DrawerPlan<'a>, vectors: &[Vec<f32>]) {
        let spec = encoder.spec();
        let write = SpanVectorWrite {
            item_id: plan.drawer_id.to_string(),
            model_id: spec.model_id.clone(),
            model_version: spec.model_version.clone(),
            spans: span_inputs(plan.content, &plan.bounds, vectors),
        };
        self.writes.push((write, plan.content));
    }

    fn stage_per_drawer(
        &mut self,
        encoder: &dyn SpanEncoder,
        plans: &[DrawerPlan<'a>],
        texts: &[String],
        gate: Option<&ForegroundGate>,
    ) -> Flow {
        for (position, plan) in plans.iter().enumerate() {
            if position > 0 && gate.is_some_and(ForegroundGate::is_busy) {
                self.gave_way = true;
                return Flow::Stop;
            }
            match encode_drawer(encoder, plan.drawer_id, &texts[plan.range.clone()], plan.bounds.len()) {
                Ok(vectors) => self.push(encoder, plan, &vectors),
                Err(DrawerFailure::Kind(kind)) => {
                    self.failed += 1;
                    self.first_failure.get_or_insert(kind);
                }
                Err(DrawerFailure::LaneFatal) => {
                    self.failed += 1;
                    return Flow::Stop;
                }
            }
        }
        Flow::Next
    }

    fn stage_group(
        &mut self,
        encoder: &dyn SpanEncoder,
        plans: &[DrawerPlan<'a>],
        texts: &[String],
        gate: Option<&ForegroundGate>,
    ) -> Flow {
        if gate.is_some_and(ForegroundGate::is_busy) {
            self.gave_way = true;
            return Flow::Stop;
        }
        let first = plans[0].range.start;
        let last = plans[plans.len() - 1].range.end;
        match batch_call(encoder, &texts[first..last]) {
            BatchCall::LaneOff => Flow::Stop,
            BatchCall::PerDrawer => self.stage_per_drawer(encoder, plans, texts, gate),
            BatchCall::Vectors(vectors) => {
                for plan in plans {
                    self.push(encoder, plan, &vectors[plan.range.start - first..plan.range.end - first]);
                }
                Flow::Next
            }
        }
    }
}

pub(super) fn stage_span_writes<'a>(
    encoder: &dyn SpanEncoder,
    plans: &[DrawerPlan<'a>],
    texts: &[String],
    max_spans: usize,
    gate: Option<&ForegroundGate>,
) -> StagedSpanWrites<'a> {
    let mut staged = StagedSpanWrites::default();
    let ranges: Vec<Range<usize>> = plans.iter().map(|plan| plan.range.clone()).collect();
    for group in span_encode_groups(&ranges, max_spans) {
        if let Flow::Stop = staged.stage_group(encoder, &plans[group], texts, gate) {
            break;
        }
    }
    if staged.gave_way {
        eprintln!(
            "mootx01 span encode: {} owed, gave way",
            plans.len() - staged.writes.len() - staged.failed
        );
    }
    staged
}
