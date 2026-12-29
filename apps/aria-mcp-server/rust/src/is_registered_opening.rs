use genius_locus_kit::EstateRecordKind;

/// Whether the estate should be opened with registered posture: federated
/// identity, Keychain key store, and charter seeding. Returns `false` when
/// `in_memory` is true regardless of the record kind — `--in-memory` always
/// forces the transient posture (ARIA_MCP_SERVER_SPEC §5 item 2).
///
/// Kept out of `main()` so that estate-selection tests can verify the
/// condition with records from a scratch catalog. A mutation that drops
/// `&& !in_memory` makes `in_memory_always_transient_whatever_the_record_kind` red.
pub(crate) fn is_registered_opening(kind: &EstateRecordKind, in_memory: bool) -> bool {
    *kind == EstateRecordKind::Registered && !in_memory
}

/// Estate-selection tests: verify `is_registered_opening` with records drawn
/// from a real scratch catalog via the `test-seams` seam.
///
/// The configuration-directory override is per thread, so it does not collide
/// between tests. Each test holds `CATALOG_LOCK` for its duration because every
/// test in the process shares one scratch folder (`aria-mcp-sel-<pid>`): one
/// test's drop removes the folder another would still be reading.
#[cfg(test)]
#[path = "is_registered_opening/is_registered_opening_tests.rs"]
mod estate_selection_tests;
