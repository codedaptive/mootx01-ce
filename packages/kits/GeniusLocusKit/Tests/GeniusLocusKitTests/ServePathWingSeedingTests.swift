// ServePathWingSeedingTests.swift
// T19–T21: seedDefaultWings on the serve-style open path. The suite comment below
// has the design notes; EstateProvisionLifecycleTests.swift indexes T1–T13 and the shared helpers.

import Testing
import Foundation
import LocusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - Serve-path wing seeding via seedDefaultWings

/// Tests proving that the SERVE-STYLE open path (bare Estate.create → kit.open →
/// kit.seedDefaultWings) produces the same seven wings as the provision path.
///
/// Background: `mootx01 serve` opens estates via `Estate.create` + `kit.open` +
/// `kit.wireGLKSubstores` — it does NOT call `provision`, so a served estate has
/// no wings until `seedDefaultWings` runs. `seedDefaultWings` is a public, idempotent
/// method on GeniusLocusKit, and ServeCommand calls it after `wireGLKSubstores`.
///
/// T19: Serve-style open + seedDefaultWings yields exactly 7 wings each with a hint drawer.
/// T20: Calling seedDefaultWings twice (idempotency) still yields exactly 7 wings.
/// T21: seedDefaultWings on a provision-created estate is a no-op (still 7 wings, no duplicates).
@Suite("wing organization — Serve-Path Wing Seeding (seedDefaultWings)", .scratchDirectory)
struct ServePathWingSeedingTests {

    // MARK: - T19: bare open + seedDefaultWings produces 7 wings

    /// A serve-style open (Estate.create → kit.open) followed by seedDefaultWings
    /// must produce exactly 7 wings, each with one hint drawer (AI_Charter_Hint room).
    ///
    /// This is the exact flow that `mootx01 serve` executes:
    ///   1. LocusKit.Estate.create (raw create — no provision, no wing seeding)
    ///   2. kit.open (admits estate to registry, issues handle)
    ///   3. kit.seedDefaultWings (seeds missing wings idempotently)
    @Test
    func serveStyleOpenThenSeedDefaultWingsYieldsSevenWings() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)

        // Serve-style open: create + open (not provision).
        _ = try await LocusKit.Estate.create(storage: storage, owner: provisionTestOwner, now: now)
        let handle = try await kit.open(storage: storage, owner: provisionTestOwner, now: now)
        defer { Task { try? await kit.close(handle) } }

        // Before seeding: the bare opened estate must have NO wing drawers.
        let estateBefore = try await kit.estate(for: handle)
        let drawersBefore = try await estateBefore.allDrawers()
        #expect(drawersBefore.isEmpty,
            "bare open (no provision) must produce zero drawers — wings are absent")

        // seedDefaultWings seeds the 7 default wings idempotently.
        try await kit.seedDefaultWings(for: handle, now: now)

        // After seeding: exactly 7 wings each with one hint drawer (AI_Charter_Hint room).
        let estateAfter = try await kit.estate(for: handle)
        let allDrawers = try await estateAfter.allDrawers()
        let hints = allDrawers.filter { $0.addedBy == LocusKit.hintAddedBy }

        // Resolve display names to verify wing assignment.
        let nodeNames = try await estateAfter.resolveNodeNames(parentNodeIds: hints.map(\.parentNodeId))
        let wingNames = Set(hints.compactMap { nodeNames[$0.parentNodeId]?.wing })
        let expectedWings = Set(LocusKit.defaultWings.map(\.name))
        #expect(wingNames == expectedWings,
            "seedDefaultWings must produce exactly the 7 default wing names; got \(wingNames)")
        #expect(hints.count == LocusKit.defaultWings.count,
            "must have exactly one hint drawer per wing; got \(hints.count)")

        // Verify each wing has exactly one hint drawer.
        for wing in LocusKit.defaultWings {
            let wingHints = hints.filter { nodeNames[$0.parentNodeId]?.wing == wing.name }
            #expect(wingHints.count == 1,
                "wing '\(wing.name)' must have exactly 1 hint drawer after seedDefaultWings; got \(wingHints.count)")
        }
    }

    // MARK: - T20: idempotency — calling seedDefaultWings twice does not duplicate charters

    /// Calling seedDefaultWings twice on the same estate must NOT produce duplicate
    /// hint drawers. After two calls: still exactly 7 wings, one hint drawer each.
    ///
    /// This is the serve restart scenario: process exits, restarts, opens the same
    /// estate, calls seedDefaultWings again — must be a no-op on the second call.
    @Test
    func seedDefaultWingsTwiceIsIdempotentNoDuplicateCharters() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)

        _ = try await LocusKit.Estate.create(storage: storage, owner: provisionTestOwner, now: now)
        let handle = try await kit.open(storage: storage, owner: provisionTestOwner, now: now)
        defer { Task { try? await kit.close(handle) } }

        // First call seeds 7 wings.
        try await kit.seedDefaultWings(for: handle, now: now)

        // Second call must be a no-op (no additional drawers inserted).
        try await kit.seedDefaultWings(for: handle, now: now)

        let estate = try await kit.estate(for: handle)
        let allDrawers = try await estate.allDrawers()
        let hints = allDrawers.filter { $0.addedBy == LocusKit.hintAddedBy }

        // Still exactly 7 wings — no duplicates from the second call.
        #expect(hints.count == LocusKit.defaultWings.count,
            "seedDefaultWings called twice must not produce duplicate hint drawers; got \(hints.count)")

        // Resolve display names to verify per-wing hint drawer uniqueness.
        let nodeNames = try await estate.resolveNodeNames(parentNodeIds: hints.map(\.parentNodeId))
        for wing in LocusKit.defaultWings {
            let wingHints = hints.filter { nodeNames[$0.parentNodeId]?.wing == wing.name }
            #expect(wingHints.count == 1,
                "wing '\(wing.name)' must still have exactly 1 hint drawer after second seedDefaultWings; got \(wingHints.count)")
        }
    }

    // MARK: - T21: seedDefaultWings on a provisioned estate is a no-op

    /// `provision` already seeds 7 wings. Calling `seedDefaultWings` on a
    /// provisioned estate must add zero new drawers — all wings are already present.
    ///
    /// This proves that calling seedDefaultWings from the serve path on an estate
    /// that was provisioned via `provision` (and then re-opened via serve) is safe.
    @Test
    func seedDefaultWingsOnProvisionedEstateIsNoOp() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)

        // Provision seeds 7 wings as part of its flow.
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: provisionTestOwner, params: glkParams(), now: now)
        defer { Task { try? await kit.close(handle) } }

        let estateBefore = try await kit.estate(for: handle)
        let drawersBefore = try await estateBefore.allDrawers()
        let hintsBefore = drawersBefore.filter { $0.addedBy == LocusKit.hintAddedBy }
        #expect(hintsBefore.count == LocusKit.defaultWings.count,
            "provision must have seeded exactly 7 hint drawers")

        // Calling seedDefaultWings on a fully-seeded estate must be a complete no-op.
        try await kit.seedDefaultWings(for: handle, now: now)

        let estateAfter = try await kit.estate(for: handle)
        let drawersAfter = try await estateAfter.allDrawers()
        let hintsAfter = drawersAfter.filter { $0.addedBy == LocusKit.hintAddedBy }

        // Hint drawer count must be unchanged — no duplicates added.
        #expect(hintsAfter.count == hintsBefore.count,
            "seedDefaultWings on a provisioned estate must add 0 hint drawers; before=\(hintsBefore.count), after=\(hintsAfter.count)")
    }
}
