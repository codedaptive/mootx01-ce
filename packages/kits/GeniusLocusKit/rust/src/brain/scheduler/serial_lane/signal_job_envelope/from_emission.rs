// `SignalJobEnvelope::from_emission`: encodes one `SignalEmission` into its
// wire envelope.

use super::SignalJobEnvelope;
use crate::brain::scheduler::api::*;

impl SignalJobEnvelope {
    /// Encode a `SignalEmission` into an envelope ready to serialize as job payload.
    pub(crate) fn from_emission(signal_id: &SignalID, emission: &SignalEmission) -> Self {
        let class_tag = emission.class_tag().to_string();
        match emission {
            SignalEmission::Propose(frame) => SignalJobEnvelope {
                signal_id: signal_id.0.clone(),
                class_tag,
                propose_target: Some(frame.target.clone()),
                propose_kind: Some(frame.kind.raw_value().to_string()),
                propose_justification: frame.justification.clone(),
                associate_a: None,
                associate_b: None,
                associate_weight: None,
                mutate_kind: None,
                diagnostic_title: None,
                diagnostic_detail: None,
                diagnostic_observed_at_nanos: None,
            },
            SignalEmission::Associate(frame) => SignalJobEnvelope {
                signal_id: signal_id.0.clone(),
                class_tag,
                propose_target: None,
                propose_kind: None,
                propose_justification: None,
                associate_a: Some(frame.a.clone()),
                associate_b: Some(frame.b.clone()),
                associate_weight: Some(frame.weight),
                mutate_kind: None,
                diagnostic_title: None,
                diagnostic_detail: None,
                diagnostic_observed_at_nanos: None,
            },
            SignalEmission::MutateCandidate { row_id, kind } => SignalJobEnvelope {
                signal_id: signal_id.0.clone(),
                class_tag,
                propose_target: Some(row_id.clone()),
                propose_kind: None,
                propose_justification: None,
                associate_a: None,
                associate_b: None,
                associate_weight: None,
                mutate_kind: Some(kind.tag().to_string()),
                diagnostic_title: None,
                diagnostic_detail: None,
                diagnostic_observed_at_nanos: None,
            },
            SignalEmission::Diagnostic(report) => SignalJobEnvelope {
                signal_id: signal_id.0.clone(),
                class_tag,
                propose_target: None,
                propose_kind: None,
                propose_justification: None,
                associate_a: None,
                associate_b: None,
                associate_weight: None,
                mutate_kind: None,
                diagnostic_title: Some(report.title.clone()),
                diagnostic_detail: Some(report.detail.clone()),
                diagnostic_observed_at_nanos: Some(report.observed_at_nanos),
            },
        }
    }
}
