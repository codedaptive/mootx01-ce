// rebuild_derived_accelerators_parity.rs — the Rust side of the shared
// `EstateCoordinator::rebuild_derived_accelerators` contract (ruling S-79), and
// the S-100 gate: a frozen handle rebuilds its matrix tier in memory and writes
// no vector sidecar, on both the storage-backed and the bare branch.
//
// The S-79 tests mirror the cases in the Swift suite, with different test names:
// RebuildDerivedAcceleratorsParityTests. The S-100 tests observe the sidecar
// through `VectorStore::sidecar_write_count`, the SynapseKit instrumentation
// counter for on-disk sidecar writes.
// The draining case needs a Draining mount state that the public `drain` never
// leaves behind, so it is a unit test in coordinator/tests/accelerators.rs (`rebuild_draining_is_quiesced`).

mod frozen_sidecar;
mod held_pass_clock;
mod rebuild_contract;
mod support;
