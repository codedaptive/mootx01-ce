//! Anticipate — the conscious "what tends to work" recipe (Lens 8, Prediction).
//! Learn, from the estate's own memories, which capture actions reach a target
//! outcome: each drawer is an (action = capture channel, outcome = content
//! kind, success = user-confirmed) observation fed to NeuronKit `anticipate`
//! (SubstrateML's action-outcome matrix). "To reach Y, you tend to do X."
//!
//! This is the learned action-outcome lens (the T-matrix), distinct from the
//! explicit-tunnel signal in `tunnel_successor_recipe`.
//! Read-only. It declares no NeuronKitCapability: it sequences a recall and
//! the action-outcome model.
//!
//! Success is user confirmation: `EstateCoordinator::mutate` with
//! `MutationKind::Confirm` moves a row to UserConfirmed. A single recall
//! returns either confirmed or unconfirmed rows, never both; absent a
//! confirmation filter the evaluator defaults to the UserConfirmed ceiling.
//! Differentiation needs both, so this recipe owns that axis. It unions a
//! confirmed recall (success = true) and an unconfirmed recall (success =
//! false), both scoped by the caller's `frame` with any confirmation-level
//! filter stripped.

mod run_anticipate;

pub use run_anticipate::run_anticipate;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
