//! EngramLib -- product-facing API for similarity, retrieval, and
//! aggregation over 256-bit engrams.
//!
//! Wraps the substrate kernel behind a stable surface. Consumers see
//! `Engram`, `Match`, and the `EngramLib` functions. Kernel selection is
//! internal to this crate and is not part of the surface; the engram
//! representation is the substrate's `Fingerprint256`, named by the
//! `Engram` alias in `engram.rs`.
//!
//! `Engram` is a type alias for `substrate_types::fingerprint256::
//! Fingerprint256` -- substrate primitives (`Engram::new`,
//! `Engram::ZERO`, the public `block0`..`block3` fields, the bit
//! accessors, `wire_bytes` and `from_wire_bytes`) are the canonical
//! surface and used directly. EngramLib does not wrap them; it names
//! the error `from_wire_bytes` returns `WireError`, so a consumer
//! needs no direct dependency on `substrate_types`.
//!
//! ```ignore
//! use engram_lib::{Engram, EngramLib};
//!
//! let probe = Engram::new(0xDEAD, 0xBEEF, 0xCAFE, 0xBABE);
//! let estate: Vec<Engram> = load_from_store();
//! let matches = EngramLib::find_nearest(&probe, &estate, 10);
//! ```
//!
//! The `EngramLib` functions are stateless and thread-safe. For hot
//! loops, `EngramLib::session()` holds one kernel instance instead of
//! selecting one for each kernel-backed static call.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Consult docs/engineering/HARNESS_REFERENCE.md for substrate primitives
// and their packages before implementing substrate math. The reference also
// identifies orchestration primitives such as AuditGate in SubstrateLib.
//
// Not every call goes to the kernel: pair union (`union_pair`) is the
// substrate's `Fingerprint256::zip4` with OR, and Jaccard is
// `substrate_types::jaccard::similarity`. Set union (`union`) goes to the
// kernel.
// ─────────────────────────────────────────────────────────────────

mod engram;
pub use engram::Engram;
/// The error `Engram::from_wire_bytes` returns when the input is not 32
/// bytes: the substrate's `Fingerprint256Error` under the name EngramLib
/// consumers use.
pub use substrate_types::fingerprint256::Fingerprint256Error as WireError;

mod matchx;
pub mod morton_key;
pub use morton_key::{chest_placement, KeyRange, MortonKey};
pub use matchx::Match;

mod engram_lib;
mod engram_lib_impl;
pub use engram_lib::EngramLib;

mod session;
pub use session::Session;

#[cfg(test)]
mod find_nearest_large_k_tests;
