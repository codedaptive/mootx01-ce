//! Shadow generation lifecycle regression tests.
//!
//! Governs the invariant: every vector row on disk is at either the model's
//! serving_generation OR its 'building' shadow generation in the registry.
//! No third state exists.
//!
//! Covers abandon, re-begin over a stale shadow, reclaim keeping every building
//! shadow (including one left by a prior process), and
//! the binary rebuild respecting generation. The float section covers the float
//! query and write paths after a cold reopen: both must take the generation from the
//! registry, because the in-memory generation caches are empty after a reopen.

mod store;
mod writes;
mod raw_reads;

mod serving_generation_reads;
mod resident_serving;
mod abandon;
mod reopen_publish;
mod reclaim;
mod bounded_generations;
mod writes_after_reopen;
mod shadow_after_reopen;
mod write_survives_reclaim;
mod abandon_after_reopen;

use std::sync::Arc;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, ResidencyHint, SqliteStorage, Storage,
    StoragePredicate, TypedValue,
};
use uuid::Uuid;
use engram_lib::Engram;
use synapsekit::{FloatMetric, VectorMatch, VectorPayload, VectorPayloadInput, VectorStore};

use store::*;
use writes::*;
use raw_reads::*;

const FILED_AT: i64 = 1_700_000_000;

// ── Float reopen: serving generation after publish + cold reopen ─────────────
//
// A cold reopen leaves the in-memory generation caches (serving_generations,
// shadow_generations) empty. The `vector_generations` registry is the durable
// source of truth. Every float path must take the generation from the registry,
// not from the empty cache: the resident float index build, the DiskBacked table
// scan (nearest and farthest), and the float write routing (add_payload and
// add_payloads).

/// Serving-generation float rows, written before the shadow opens (generation 0).
/// Axis-aligned vectors are non-zero, which cosine needs. Equal cosine to a probe
/// produces ties in rank order; the assertions check membership and generation,
/// never rank order, so those ties do not affect them.
const OLD_ROWS: [(&str, [f32; 4]); 3] = [
    ("old-0", [1.0, 0.0, 0.0, 0.0]),
    ("old-1", [0.0, 1.0, 0.0, 0.0]),
    ("old-2", [0.0, 0.0, 1.0, 0.0]),
];

/// Shadow-generation float rows, written before publish (generation 1).
const NEW_ROWS: [(&str, [f32; 4]); 2] = [
    ("new-0", [0.0, 0.0, 0.0, 1.0]),
    ("new-1", [1.0, 1.0, 1.0, 1.0]),
];
