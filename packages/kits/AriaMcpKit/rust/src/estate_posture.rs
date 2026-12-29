//! estate_posture.rs — the live / frozen posture of a served estate.
//!
//! A frozen serve makes a served estate behave like a read-only, side-effect-
//! free snapshot: no background workers are spawned, no recall traces or
//! reward marks are written on the read path, and every mutating tool is
//! refused. The posture lives on the serve process and its dispatcher only;
//! nothing about it is persisted in the estate.

mod estate_posture_impl;
mod estate_posture_type;
mod frozen_http_refusal_line;
mod frozen_refusal;
#[cfg(test)]
mod estate_posture_impl_tests;
#[cfg(test)]
mod frozen_http_refusal_line_tests;
#[cfg(test)]
mod frozen_refusal_tests;

pub use estate_posture_type::EstatePosture;
