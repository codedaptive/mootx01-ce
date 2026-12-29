//! The receiver gate that decided one `accept_transferred_derivation`, with the
//! disposition it returned. Swift twin: `ReceiverAcceptanceDecision`.
//! `ReceiverAcceptanceStage`, the gate, is defined in the submodule
//! `receiver_acceptance_decision/receiver_acceptance_stage.rs` and re-exported here,
//! as `ReceiverAcceptanceDecision.Stage` is nested in Swift.
//! Both are `pub(crate)`: visible only inside this crate, so only the crate's own
//! `#[cfg(test)]` unit tests read the stage and the reason; the integration tests
//! under `rust/tests` cannot. Swift's `@_spi(Testing) public` is visible to other
//! modules, and its integration test target imports it. The `stage` and `reason`
//! fields exist only in `cfg(test)` builds, as Swift keeps the decision only in
//! DEBUG builds (`#if DEBUG`). `EstateCoordinator::decided` returns the disposition
//! in every build and, in `cfg(test)` builds only, keeps the decision as the
//! estate's last (`EstateCoordinator::receiver_acceptance_decision`), so a test can
//! name the gate behind a disposition without redoing the receiver's checks.
use super::DerivationDisposition;

mod receiver_acceptance_stage;

pub(crate) use receiver_acceptance_stage::ReceiverAcceptanceStage;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReceiverAcceptanceDecision {
    #[cfg(test)]
    pub(crate) stage: ReceiverAcceptanceStage,
    pub(crate) disposition: DerivationDisposition,
    #[cfg(test)]
    pub(crate) reason: Option<String>,
}

impl ReceiverAcceptanceDecision {
    pub(crate) fn new(stage: ReceiverAcceptanceStage, disposition: DerivationDisposition) -> Self {
        #[cfg(not(test))]
        let _ = stage;
        Self {
            #[cfg(test)]
            stage,
            disposition,
            #[cfg(test)]
            reason: None,
        }
    }

    pub(crate) fn with_reason(self, reason: impl Into<String>) -> Self {
        #[cfg(test)]
        return Self { reason: Some(reason.into()), ..self };
        #[cfg(not(test))]
        {
            let _ = reason;
            self
        }
    }
}
