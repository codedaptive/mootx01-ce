//! Frozen posture tests.
//!
//! Coverage:
//!   1. A frozen dispatcher refuses `moot_file_memory` / `moot_update_memory`
//!      with the v2 estate_frozen error code and no side effect, allows
//!      `moot_memory_search` and `moot_estate_status`, and leaves the memory
//!      count unchanged; a live dispatcher accepts writes.
//!   2. A frozen search then dereference writes no recall-trace rows and
//!      leaves the reward mark untouched (probed through `mark_recall_used`,
//!      which returns the number of rows it flips).
//!   3. `moot_synthesize` reads candidates and generates text; it writes no
//!      drawer, packet, journal, meta, trace, or reward. A frozen dispatcher
//!      must let it through, and the estate must be byte-identical before and
//!      after the call.
//!   4. The refused set observed at the dispatcher is the mutation
//!      inventory's refused set: every listed tool, given decodable arguments
//!      from the shared fixture `Tests/Conformance/aria_v2_frozen_refusal_calls.json`,
//!      is refused with estate_frozen, and every read tool, given decodable
//!      arguments from the same fixture, is not.
//!
//! The posture is injected with `with_posture`, never through the process
//! environment: std::env is process-global and the test runner is parallel.
//! `EstatePosture` resolution itself is covered by the unit tests in
//! `estate_posture.rs`.

mod support;
mod posture;
mod refusal_set;
