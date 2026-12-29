// `SerialLaneScheduler::apply_emission`: routes one drained emission through
// the dispatcher and records the outcome.

use super::{Dispatcher, SerialLaneScheduler};
use crate::brain::scheduler::api::*;

impl<D: Dispatcher> SerialLaneScheduler<D> {
    pub(super) fn apply_emission(
        &self,
        _id: &SignalID,
        emission: &SignalEmission,
        now_nanos: i64,
    ) -> SignalRouteOutcome {
        match emission {
            SignalEmission::Propose(frame) => {
                match self.dispatcher.dispatch_propose(&self.handle, frame, now_nanos) {
                    Ok(true) => SignalRouteOutcome::Routed { verb: "propose".into() },
                    Ok(false) => SignalRouteOutcome::RoutedButVerbStubbed { verb: "propose".into() },
                    Err(reason) => SignalRouteOutcome::RouteFailed {
                        verb: "propose".into(),
                        reason,
                    },
                }
            }
            SignalEmission::Associate(frame) => {
                match self.dispatcher.dispatch_associate(&self.handle, frame, now_nanos) {
                    Ok(true) => SignalRouteOutcome::Routed { verb: "associate".into() },
                    Ok(false) => {
                        SignalRouteOutcome::RoutedButVerbStubbed { verb: "associate".into() }
                    }
                    Err(reason) => SignalRouteOutcome::RouteFailed {
                        verb: "associate".into(),
                        reason,
                    },
                }
            }
            SignalEmission::MutateCandidate { row_id, kind } => {
                // §11.1: routed through `propose` for confirmation. Build a
                // ProposalFrame with kind=MutateCandidate and the source mutation's
                // case tag in the justification so downstream consumers can identify it.
                let frame = ProposalFrame {
                    target: row_id.clone(),
                    kind: ProposalKind::MutateCandidate,
                    justification: Some(format!("kind={}", kind.tag())),
                };
                match self.dispatcher.dispatch_propose(&self.handle, &frame, now_nanos) {
                    Ok(true) => SignalRouteOutcome::Routed { verb: "propose".into() },
                    Ok(false) => SignalRouteOutcome::RoutedButVerbStubbed { verb: "propose".into() },
                    Err(reason) => SignalRouteOutcome::RouteFailed {
                        verb: "propose".into(),
                        reason,
                    },
                }
            }
            SignalEmission::Diagnostic(_) => SignalRouteOutcome::DiagnosticRecorded,
        }
    }
}
