// CrossSpellingIDBindingTests.swift: cross-spelling id binding on the MCP surface. The suite and
// its fixed fixtures live here; its tests are in the CrossSpellingIDBindingTests+<Topic>.swift
// extensions beside this file, the harness in CrossSpellingIDBindingTests+Support.swift.

import Testing
import Foundation
import GeniusLocusKit
@testable import LocusKit // @testable: Estate.store, DrawerStore.addDrawer and Estate.addTunnel are internal
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

/// Cross-spelling id binding on the MCP surface.
///
/// The two ports write a UUID id in different letter cases: Swift the
/// uppercase `uuidString`, Rust the lowercase `Uuid::to_string`. One estate can
/// hold both. Every AriaMcpKit lookup on a LocusKit id column goes through
/// LocusKit's shared lookup (`LocusID.spellings`, `LocusID.key`,
/// `StoragePredicate.idIn`), so a drawer stored in Rust's spelling is found by
/// every operation, a reference the surface writes carries the drawer's STORED
/// spelling, and the wire still prints canonical lowercase.
///
/// Every test plants drawers stored in the lowercase (Rust) spelling, with ids
/// that carry hex letters so the two spellings differ, and drives a real
/// `tools/call` through `ARIA_MCPDispatcher.handle`.
///
/// The review-tunnel tests pin the endpoint gate: each non-nil endpoint is
/// resolved in every spelling, and an endpoint that resolves to no row, whose
/// read fails, or whose sensitivity is above the caller's ceiling refuses the
/// review with `mutation_unavailable`.
///
/// Twins: `rust/tests/cross_spelling_id_binding_tests.rs` (snake_case names).
///
/// `.serialized`: each test opens a live in-memory estate; one at a time avoids
/// GeniusLocusKit actor contention.
@Suite("Cross-spelling id binding (S-238)", .serialized)
struct CrossSpellingIDBindingTests {

    /// Fixed ids with hex letters, so uppercase and lowercase differ.
    static let idA = UUID(uuidString: "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D")!
    static let idB = UUID(uuidString: "B2C3D4E5-F6A7-4B8C-9DAE-1F2A3B4C5D6E")!
    static let idC = UUID(uuidString: "C3D4E5F6-A7B8-4C9D-AEBF-2A3B4C5D6E7F")!

    /// The event time stamped on the lens target and on its uppercase
    /// duplicate copy (`plantDuplicate`).
    static let upperEvent = Date(timeIntervalSince1970: 1_791_220_950)
}
