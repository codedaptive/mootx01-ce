// ImportPolicyTests.swift
//
// Pins the bound on `ImportPolicy.bulkWindow`, the rows per windowed bulk import
// transaction. Twin: Rust `import_policy::tests::bulk_window_is_bounded`.
// Pure unit test: no estate, no I/O.

import Testing
@testable import VaultKit

@Suite("Import policy")
struct ImportPolicyTests {

    /// The bulk window is positive and at most 4,000 rows.
    @Test func bulkWindowIsBounded() {
        // The window is sized by how long one transaction holds the SQLite write
        // gate, not by memory: hold time grows linearly with rows (10,000 rows
        // held the gate for 10 to 18 s in a debug build), and every other writer
        // on the estate connection waits behind it. The 4,000-row ceiling is a
        // contract, not a tuning value.
        #expect(ImportPolicy.bulkWindow > 0)
        #expect(ImportPolicy.bulkWindow <= 4_000)
    }
}
