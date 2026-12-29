//! The fixed prefix every provider basis and counts blob starts with:
//!
//!   MAGIC (4 ASCII bytes naming the provider) | FORMAT_VERSION (1 byte) | payload
//!
//! The runtime codec lives in `corpus-kit-providers` (`basis_codec.rs`). Core's
//! runtime gate reads only this five-byte frame; the explicit retired-counts
//! upgrade separately performs frozen full-payload validation. The runtime gate
//! compares a PERSISTED blob against the frame the CURRENT provider writes for
//! the same magic. That comparison is how an estate written by an earlier codec
//! is recognised at
//! open: the persisted basis is not decoded as if it were the current one
//! (the codec would refuse it), and it is not silently served — the slot
//! opens untrained and the ordinary reconcile / upgrade retrain publishes a
//! current basis over it.

mod format_version;
mod is_stale_version;
mod length;
mod magic;

pub use format_version::format_version;
pub use is_stale_version::is_stale_version;
pub use length::LENGTH;
pub use magic::magic;

#[cfg(test)]
mod tests;
