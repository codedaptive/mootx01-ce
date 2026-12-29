//! The storage refusal for an estate clock that cannot draw a stamp inside a
//! storage write (ruling R-295, S-694). Re-exported from `crate::inbound_sync`, whose paths
//! callers and the INTERFACE name.

mod clock_exhausted_refusal;
mod clock_refusal_fn;

pub use self::clock_exhausted_refusal::CLOCK_EXHAUSTED_REFUSAL;
pub(crate) use self::clock_refusal_fn::clock_refusal;
