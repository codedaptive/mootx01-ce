//! NeuronKit capability set and the pre-execution capability gate.
//!
//! A recipe verifies its declared capabilities are available BEFORE any
//! execution begins (COGNITIONKIT_SPEC § 4, B-5 (§ 7)). The gate reports the FIRST
//! missing capability in declaration order, so the failure is deterministic.
//!
//! The time lenses (moment, rhythm, precedence, complexity) declare no
//! capabilities: their entry points are pure math with no capability gate.

mod neuron_kit_capability;
mod shipped_capabilities;
mod verify_capabilities;

pub use neuron_kit_capability::NeuronKitCapability;
pub use shipped_capabilities::shipped_capabilities;
pub use verify_capabilities::verify_capabilities;

#[cfg(test)]
mod tests;
