//! SPEC B-13h install guard: a rebuild or a query-path load
//! reads the `vectors` table, releases the state lock, then installs the
//! graph it built. A serving write or delete that lands between the read and
//! the install must not be lost: the installed graph holds every serving row
//! written before its install and no row deleted before it, and a load never
//! replaces a graph installed while it was reading.
//!
//! The interleave is forced through the test-only seam
//! `VectorStore::arm_hnsw_install_interleave`, which runs a hook between the
//! table read and the install of the next rebuild, load or exact build.
//!
//! Gate 5 (SPEC B-16a): a float batch into a shadow generation
//! leaves the serving model's graph, float index, live count and membership
//! epoch as they were.
//!
//! Gates 6 and 7 (SPEC B-13h): the query-path build of the exact
//! float index reads the table and installs. A delete in between is not
//! served (gate 6a under cosine, 6b under L2), and a write in between is. The
//! Rust build holds the state lock from its read to its install, so the
//! locked half of the write or delete runs after the install and acts on the
//! installed index; the gates pin that. Each runs the real delete or write on
//! a thread and lands its table commit inside the build, so a build that let
//! the lock go between its read and its install fails the gate: gate 6
//! through `delete_and_tombstone`, gate 7 through `add_payload` held at the
//! write-mirror seam's `Routed` site.
//!
//! Gates 8 to 10 and 12 (SPEC B-13h):
//! `publish_shadow_generation` retries a rebuild the install guard
//! abandoned, three attempts in all. A counting probe re-arms the seam at the
//! `Rebuild` site for every attempt and writes a serving row into the first N
//! of them. One interfering attempt: the second installs a graph holding the
//! write (gate 8). Two: the third and last attempt installs a graph holding
//! both writes (gate 12). Every attempt interfering: the swap stops after
//! three and the exact index answers (gate 9). None interfering: one attempt
//! (gate 10). Gate 11: the
//! first attempt's hook commits a publish flip of another model, which
//! abandons that attempt through the flip epoch alone; the second attempt,
//! reading the epoch afresh, installs.
//!
//! Gate 13 (SPEC B-13h): the same flip-epoch guard on the query-path load. A
//! cosine query loads the persisted graph; the load's hook commits a publish
//! flip of another model between the table read and the install, so the load
//! installs nothing and the exact index answers with the exact top hits. The
//! other half of that guard, a flip still open at the install, lives in
//! `tests/shadow_swap_tests/flip_window.rs` (`load_refuses_install_while_publish_flip_open`),
//! because holding a real flip open across a query needs that suite's fault
//! storage.
//!
//! In-crate rather than under `tests/` because the seam and the node-count
//! probe are `cfg(test)`. Twin:
//! `Tests/SynapseKitTests/HNSWInstallGuardTests.swift` (same gates, same
//! corpus shape).
//!
//! Gates 1 to 5 and 8 to 13 seed 20 float rows of dimension 8 with an HNSW
//! threshold of 10, so the cosine query path routes through the HNSW graph
//! when one is resident. Gates 6 and 7
//! seed the same rows under a threshold of 1000, so every query takes the
//! exact index. Gates 3 and 6 assert on plain `find_nearest_float` (no
//! accepting filter), so no caller filter can mask a deleted row an index
//! still serves.

use super::*;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};

mod support;
mod exact_support;
mod swap_support;
mod membership_and_scoped_publish;
mod stale_lanes;
mod rebuild_and_load_interleaves;
mod shadow_batch;
mod exact_build_interleaves;
mod swap_retries;
mod swap_flip_epoch;
mod load_flip_epoch;

use support::*;
use exact_support::*;
use swap_support::*;
