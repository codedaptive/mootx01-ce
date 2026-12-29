//! SPEC B-13h mirror order and change of kind.
//!
//! Gates 1 and 2: two single-row float writes to one key can commit
//! A then B and reach their mirrors B then A. The mirror follows the commit
//! order: once both writes have returned, the resident float index, the HNSW
//! graph and `find_nearest_float` answer B, the row the table holds. Gate 1
//! runs with a rebuilt graph resident, gate 2a with a graph loaded from its
//! persisted topology, gate 2b below the HNSW threshold on the exact index.
//!
//! Gate 3: a write that changes the kind at a key leaves nothing of
//! the old kind serving the key and moves the model's membership epoch, in
//! both directions: `add_payload` (3a binary over float, 3b float over
//! binary), `add_payloads` (3c, 3d) and `add_vectors` (3e, binary over float).
//! Gates 3a to 3e seed above the HNSW threshold with a graph resident. Gate
//! 3f runs 3a below the threshold, where the exact float index answers every
//! query. Gate 3g lands 3a's binary write between an HNSW rebuild's table
//! read and its install: the rebuild abandons, and the next query serves
//! nothing of the float the write replaced.
//!
//! Gate 4: a second write to the key leaves one live slot at the key
//! and the live float count unchanged. The Rust mirror retires and adds a
//! float slot in one lock section, so no write can land between the two; the
//! gate interleaves the second write at the first one's commit instead.
//!
//! The batch-window gate in `add_payloads_window.rs` checks a foreign commit
//! received before the mirror. Its Swift twin is
//! `foreignCommitInAddPayloadsWindowServesCommittedRow` in
//! `Tests/SynapseKitTests/SharedResidentRecoveryTests+AddPayloadsWindow.swift`,
//! at the committed seam only; Rust has no float-apply suspension.
//!
//! The write interleaves are forced through the test-only seam
//! `VectorStore::arm_write_mirror_interleave`, which runs a hook after the
//! next `add_payload` or `add_payloads` commits and before its mirror, with the
//! state lock released. Gate 3g's rebuild interleave goes through
//! `VectorStore::arm_hnsw_install_interleave`, which runs a hook between the
//! next rebuild's table read and its install, the state lock also released.
//!
//! In-crate rather than under `tests/` because the seam and the probes are
//! `cfg(test)`. Gates 1 and 2 have a Swift twin in
//! `Tests/SynapseKitTests/WriteMirrorOrderTests.swift`.

use super::*;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};

mod support;
mod assertions;
mod add_payloads_window;
mod batch_mirror;
mod commit_order;
mod graph_replay;
mod kind_retirement;

use support::*;
use assertions::*;
