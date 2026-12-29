//! Construction of lower failures and their mapping to service errors.

use genius_locus_kit::VerbError;
use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};
use substrate_types::RowState;

use super::{V2LowerFailure, V2MemoryMutationError, V2UpdateMutation};

impl V2LowerFailure {
    /// A failure with no substrate reason: a poisoned lock, an absent row, a
    /// refused sensitivity or policy check.
    pub fn opaque() -> Self { Self::default() }
    /// A failure carrying the substrate error, kept so a gate refusal can be
    /// told apart from unavailability.
    pub fn from_error(error: impl std::fmt::Debug) -> Self { Self { reason: Some(format!("{error:?}")), ..Self::default() } }
    /// Carry a typed verb error, retaining discipline states independently of
    /// its display-only reason so correction refusals are classified by shape.
    pub fn from_verb_error(error: VerbError) -> Self {
        let discipline_states = match &error {
            VerbError::DisciplineViolation { from, to, .. } => Some((*from, *to)),
            _ => None,
        };
        Self { reason: Some(format!("{error:?}")), discipline_states, ..Self::default() }
    }
    /// S-3 protects the row: an erase of a memory that was
    /// ever accepted, refused as a type by GLK. Renders as `gate_refused` with
    /// `interface_tools::EVER_ACCEPTED_ERASE_MESSAGE`.
    pub fn ever_accepted_refused() -> Self { Self { typed: Some(V2MemoryMutationError::EverAcceptedRefused), ..Self::default() } }
    /// Map typed refusals and recognised lifecycle-gate text to service errors.
    /// A correction's same-state discipline violation becomes `GateRefused`
    /// only for a defined non-active state, using the shared table's phrase.
    /// Its reason is display text, not a classification key; active or
    /// unassigned raws stay `Unavailable` without a recognised gate sentinel.
    /// Every row but the tombstone's was resolved under the caller's ceiling
    /// before the lower call; the tombstone resolves by identity only, and its
    /// storage transaction checks the caller's unlock before S-3 and the gate,
    /// so a refusal it names is always for a row within the unlock. Naming the
    /// state leaks nothing the caller could not read.
    pub fn into_service_error(self, verb: &str) -> V2MemoryMutationError {
        if let Some(typed) = self.typed { return typed; }
        let correction_state = self.discipline_states
            .filter(|(from, to)| from == to)
            .and_then(|(from, _)| u8::try_from(from).ok())
            .and_then(RowState::from_raw)
            .filter(|state| *state != RowState::Active)
            .filter(|_| {
                verb == V2UpdateMutation::CorrectSensitivity(AdjectiveSensitivity::Normal).wire_name()
                    || verb == V2UpdateMutation::CorrectExportability(AdjectiveExportability::Private).wire_name()
            });
        if let Some(phrase) = correction_state.and_then(|state| {
            crate::interface_tools::describe_gate_rejection(verb, &format!("illegal state transition: {state} --mutate-->"))
        }) {
            return V2MemoryMutationError::GateRefused(phrase);
        }
        match self.reason.as_deref().and_then(|reason| crate::interface_tools::describe_gate_rejection(verb, reason)) {
            Some(phrase) => V2MemoryMutationError::GateRefused(phrase),
            None => V2MemoryMutationError::Unavailable,
        }
    }
}
