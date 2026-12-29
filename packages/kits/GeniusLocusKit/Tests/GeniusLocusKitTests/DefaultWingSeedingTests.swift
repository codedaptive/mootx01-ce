// DefaultWingSeedingTests.swift
// T14–T18: the seven default wings seeded at provision. The suite comment below
// has the design notes; EstateProvisionLifecycleTests.swift indexes T1–T13 and the shared helpers.

import Testing
import LocusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - Default wing seeding at provision

/// Seven default wings are seeded at provision.
///
/// Every provisioned estate (any kind) has seven wings, each carrying a
/// hint drawer (AI_Charter_Hint room) that describes the wing's role. The
/// default wing for `capture` is "Agentic Memory". Hint drawers are normal
/// drawers — embedded and recalled like any other drawer.
@Suite("Default Wing Seeding at Provision", .scratchDirectory)
struct DefaultWingSeedingTests {

    // MARK: - T14: seven wings present after provision

    /// A freshly provisioned estate exposes exactly 7 distinct wing names —
    /// the wing organization default wing set, drawn from `LocusKit.defaultWings`.
    @Test
    func provisionSeedsSevenDistinctWings() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: provisionTestOwner, params: glkParams(), now: fixedReferenceTime)
        defer { Task { try? await kit.close(handle) } }

        let estate = try await kit.estate(for: handle)
        let allDrawers = try await estate.allDrawers()
        let nodeNames = try await estate.resolveNodeNames(
            parentNodeIds: allDrawers.map(\.parentNodeId))
        let wingNames = Set(nodeNames.values.map(\.wing))

        let expectedWings = Set(LocusKit.defaultWings.map(\.name))
        #expect(wingNames == expectedWings,
            "provision must seed exactly the 7 default wing names; got \(wingNames)")
    }

    // MARK: - T15: each wing has a hint drawer in AI_Charter_Hint room

    /// Each of the 7 default wings has exactly one hint drawer in the
    /// `AI_Charter_Hint` room, confirming wings are created by hint filing.
    @Test
    func eachDefaultWingHasOneHintDrawer() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: provisionTestOwner, params: glkParams(), now: fixedReferenceTime)
        defer { Task { try? await kit.close(handle) } }

        let estate = try await kit.estate(for: handle)
        let allDrawers = try await estate.allDrawers()
        let hints = allDrawers.filter { $0.addedBy == LocusKit.hintAddedBy }

        #expect(hints.count == LocusKit.defaultWings.count,
            "must have one hint drawer per default wing; got \(hints.count)")

        // Resolve display names so we can verify each wing has exactly one hint drawer.
        let nodeNames = try await estate.resolveNodeNames(parentNodeIds: hints.map(\.parentNodeId))

        // Every default wing name must appear exactly once.
        for wing in LocusKit.defaultWings {
            let wingHints = hints.filter { nodeNames[$0.parentNodeId]?.wing == wing.name }
            #expect(wingHints.count == 1,
                "wing '\(wing.name)' must have exactly 1 hint drawer; got \(wingHints.count)")
        }
    }

    // MARK: - T16: default wing name is "Agentic Memory"

    /// `LocusKit.defaultWingName` is "Agentic Memory" and capture lands there.
    @Test
    func defaultWingNameIsAgenticMemory() async throws {
        #expect(LocusKit.defaultWingName == "Agentic Memory",
            "defaultWingName must be 'Agentic Memory'")

        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: provisionTestOwner, params: glkParams(), now: fixedReferenceTime)
        defer { Task { try? await kit.close(handle) } }

        let frame = CaptureFrame(
            content: "arbitrary content",
            channel: .typed,
            room: "inbox",
            latticeAnchor: .udc("001"),
            addedBy: "test",
            embeddingModelID: "test-v1"
        )
        let drawer = try await kit.capture(handle, frame, now: EstateProvisionGLKTests.captureNow)
        let estate = try await kit.estate(for: handle)
        let names = try await estate.resolveNodeNames(parentNodeIds: [drawer.parentNodeId])
        let wingName = names[drawer.parentNodeId]?.wing ?? ""
        #expect(wingName == LocusKit.defaultWingName,
            "capture without explicit wing must land in defaultWingName")
    }

    // MARK: - T17: hint drawers do NOT carry the "none" embedding sentinel

    /// Hint drawers are normal content — they must NOT carry embeddingModelID == "none".
    /// They carry a real model ID (or "estate-provision" as a non-"none" fallback if no
    /// corpus is wired at provision time). The encode pipeline embeds them normally.
    @Test
    func hintDrawersDoNotCarryNoneEmbeddingSentinel() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: provisionTestOwner, params: glkParams(), now: fixedReferenceTime)
        defer { Task { try? await kit.close(handle) } }

        let estate = try await kit.estate(for: handle)
        let allDrawers = try await estate.allDrawers()
        let hints = allDrawers.filter { $0.addedBy == LocusKit.hintAddedBy }

        for hint in hints {
            #expect(hint.embeddingModelID != "none",
                "hint drawer '\(hint.id)' must NOT have embeddingModelID == 'none'; got '\(hint.embeddingModelID)'")
        }
    }

    // MARK: - T18: seeding works for all estate kinds

    /// Wing seeding is not restricted to GLK estates — locusOnly and
    /// corpusOnly estates also receive the 7 default wings.
    @Test
    func allEstateKindsSeedDefaultWings() async throws {
        for (name, params) in [
            ("locus-only", locusOnlyParams()),
            ("corpus-only", corpusOnlyParams()),
        ] {
            let kit = GeniusLocusKit()
            let storage = makeInMemoryStorage()
            let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: provisionTestOwner, params: params, now: fixedReferenceTime)
            defer { Task { try? await kit.close(handle) } }

            let estate = try await kit.estate(for: handle)
            let allDrawers = try await estate.allDrawers()
            let nodeNames = try await estate.resolveNodeNames(
                parentNodeIds: allDrawers.map(\.parentNodeId))
            let wingNames = Set(nodeNames.values.map(\.wing))
            let expectedWings = Set(LocusKit.defaultWings.map(\.name))
            #expect(wingNames == expectedWings,
                "\(name) provision must seed all 7 default wings; got \(wingNames)")
        }
    }
}
