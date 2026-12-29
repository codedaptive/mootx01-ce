// Hybrid Logical Clock per cookbook § 5.2.
//
// HLC gives partial ordering across replicas of an estate without
// requiring synchronized clocks. Every audit row carries an HLC
// timestamp; comparison is lexicographic on (physical, logical,
// node) and total within an estate.
//
// This is the mechanism that lets two replicas of an estate
// (e.g. iPhone + Mac sharing via CloudKit) exchange audit log
// entries in any order and project to identical visible state.
// The convergence proof in cookbook § 5.4 depends on HLC
// providing a total ordering that all replicas agree on.
//
// CONSTITUTIONAL: HLC is the audit ordering; wall-clock `updated_at` is
// not used.

mod hlc;
mod hlc_impl;
mod ord_for_hlc;
mod partial_ord_for_hlc;
mod hlc_error;
mod display_for_hlc_error;
mod error_for_hlc_error;
mod hlc_generator;
mod hlc_generator_impl;

pub use hlc::HLC;
pub use hlc_error::HLCError;
pub use hlc_generator::HLCGenerator;

// Properties
//
//   monotonic per replica: every send() returns an HLC > previous.
//   causality preserved:    if A → B (send before receive on
//                           another replica), then HLC(A) < HLC(B).
//   total order:            any two HLCs compare unambiguously.
//   skew handling:          receive() takes the largest of local
//                           physical time, remote physical time and
//                           the wall clock, so a remote clock ahead of
//                           ours moves the local clock forward and
//                           never backward.
//   counter carry:          when logical_count would pass i32::MAX the
//                           stamp carries into (physical + 1, 0), so
//                           strict order holds and physical time may run
//                           ahead of the wall clock. Only the stamp
//                           (i64::MAX, i32::MAX) has no successor;
//                           advanced(), send() and receive() refuse it
//                           with HLCError::CounterExhausted.
//
// Deployment assumption (not enforced in this crate): replicas run
// NTP-synchronized clocks, so skew stays small.

#[cfg(test)]
mod tests;
