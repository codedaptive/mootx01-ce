import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import MootProductIdentity
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

/// The reference-expansion limits that the dispatcher hands to every Skim render
/// (`moot_memory_get` at depth `skim`) must reach GeniusLocusKit's
/// `distilledRendering(of:limits:)`. The Skim must then report the rendering's
/// 512-byte source-order preview and its savings line.
///
/// The Rust twins use this fixture byte for byte. Change it in both ports or in neither.
@Suite("RecallSkim reference expansion limits")
struct RecallSkimLimitsTests {
    /// One line of at least 100 Unicode scalars that ends in a newline and has no
    /// structural prefix. The complete-form distiller treats such lines as eligible
    /// for `[[TSREF:` reference compaction when the limits allow it.
    private static let fixtureLine = "The quarterly review covered the reactor schedule, the uptime figures, and the staffing plan in detail for the whole group.\n"

    /// A heading, then the line repeated 30 times, then a closing sentence. With no
    /// blank line, no positional phrase and no speaker label, PassageViews keeps the
    /// whole source as one dependency group.
    private static let fixtureSource = "## Review\n" + String(repeating: fixtureLine, count: 30) + "Review complete."

    /// Generous bounds, matching the service helper in AriaV2MemoryOperationsTests.
    private static let generous = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)

    /// A byte bound of 1 cannot hold any reconstruction, so expansion falls back to the source.
    private static let byteRestrictive = ReferenceExpansionLimits(maxBytes: 1, maxRatio: 64)

    /// The reconstruction is larger than the compacted text, so a ratio of 1 exceeds the
    /// limit and expansion falls back to the source.
    private static let ratioRestrictive = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 1)

    /// The Skim preview budget in UTF-8 bytes, as `RecallSkim` applies it.
    private static let previewBudget = 512

    /// Pins the bench clock so filing through the dispatcher is deterministic.
    private static let pinnedEnvironment = [BenchClock.envKey: "2026-09-08T00:00:00Z"]

    /// The direct render: `RecallSkim(original:limits:)` renders the distilled text
    /// under the supplied limits, and the expected values come from GeniusLocusKit
    /// and PassageViews directly.
    @Test func skimHonoursSuppliedReferenceExpansionLimits() throws {
        let reduced = GeniusLocusKit.distilledRendering(of: Self.fixtureSource, limits: Self.generous)
        // Generous limits compact the repeats into references. Each restrictive bound
        // makes the expansion fail, and the distiller returns the source unchanged.
        #expect(reduced.utf8.count < Self.fixtureSource.utf8.count)
        #expect(reduced.contains("[[TSREF:"))
        #expect(GeniusLocusKit.distilledRendering(of: Self.fixtureSource, limits: Self.byteRestrictive) == Self.fixtureSource)
        #expect(GeniusLocusKit.distilledRendering(of: Self.fixtureSource, limits: Self.ratioRestrictive) == Self.fixtureSource)

        let generousSkim = try RecallSkim(original: Self.fixtureSource, limits: Self.generous)
        let expected = try PassageViews.skim(body: reduced, budget: Self.previewBudget, ordered: false)
        #expect(generousSkim.text == expected.text)
        #expect(generousSkim.complete == expected.complete)
        #expect(generousSkim.budgetHonored == expected.budgetHonored)
        #expect(generousSkim.savings == DistilledSavings.text(
            original: Self.fixtureSource, reduced: reduced, enabled: true, skimmed: expected.text))

        // The restrictive render is the intact original. It exceeds the budget but is
        // returned whole, because an intact group is never split to meet the budget.
        for limits in [Self.byteRestrictive, Self.ratioRestrictive] {
            let restrictiveSkim = try RecallSkim(original: Self.fixtureSource, limits: limits)
            #expect(restrictiveSkim.complete)
            #expect(!restrictiveSkim.budgetHonored)
            #expect(restrictiveSkim.text == Self.fixtureSource)
            #expect(restrictiveSkim.savings == DistilledSavings.text(
                original: Self.fixtureSource, reduced: Self.fixtureSource,
                enabled: true, skimmed: Self.fixtureSource))
        }
    }

    /// The real `moot_memory_get` entry, singular and batch. The limits injected into
    /// the dispatcher set the skim object, which must equal the direct `RecallSkim`
    /// render under the same bounds. Full depth keeps the stored source and carries
    /// no skim object.
    @Test func depthSkimHonoursSuppliedReferenceExpansionLimits() async throws {
        let (kit, handle) = try await makeEstate()
        defer { Task { try? await kit.close(handle) } }
        let filing = ToolDispatcher(kit: kit, handle: handle, environment: Self.pinnedEnvironment,
                                    referenceExpansionLimits: Self.generous)
        let filed = try await filing.dispatch(name: "moot_file_memory", arguments: .object([
            "content": .string(Self.fixtureSource), "subject": .string("Recall skim limits"),
            "location": .string("skim-limits"),
        ]))
        let id = try #require(filed.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue)

        // Generous and restrictive bounds must give different skims, or the dispatcher assertions cannot tell them apart.
        let generousSkim = try RecallSkim(original: Self.fixtureSource, limits: Self.generous)
        let restrictiveSkim = try RecallSkim(original: Self.fixtureSource, limits: Self.byteRestrictive)
        let ratioRestrictiveSkim = try RecallSkim(original: Self.fixtureSource, limits: Self.ratioRestrictive)
        #expect(generousSkim.text != Self.fixtureSource)
        #expect(generousSkim.json != restrictiveSkim.json)
        #expect(generousSkim.json != ratioRestrictiveSkim.json)

        let cases: [(limits: ReferenceExpansionLimits, expected: JSONValue)] = [
            (Self.generous, generousSkim.json),
            (Self.byteRestrictive, restrictiveSkim.json),
            (Self.ratioRestrictive, ratioRestrictiveSkim.json),
        ]
        for c in cases {
            let dispatcher = ToolDispatcher(kit: kit, handle: handle, environment: Self.pinnedEnvironment,
                                            referenceExpansionLimits: c.limits)
            for batch in [false, true] {
                let args: [String: JSONValue] = [
                    batch ? "memory_ids" : "memory_id": batch ? .array([.string(id)]) : .string(id),
                    "depth": .string("skim"),
                ]
                let result = try await dispatcher.dispatch(name: "moot_memory_get", arguments: .object(args))
                let row = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue)
                let skim = try #require(row["skim"]?.objectValue)
                #expect(Set(skim.keys) == Set(["text", "complete", "budgetHonored", "savings"]))
                #expect(row["skim"] == c.expected)
                #expect(row["content"] == nil)
                #expect(row["distilled"] == nil)
                #expect(row["tunnels"] == nil)
            }

            let full = try await dispatcher.dispatch(name: "moot_memory_get", arguments: .object([
                "memory_id": .string(id), "depth": .string("full"),
            ]))
            let fullRow = try #require(full.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue)
            #expect(fullRow["content"] == .string(Self.fixtureSource))
            #expect(fullRow["skim"] == nil)
        }
    }

    /// Opens an in-memory estate, as the existing dispatcher tests do.
    private func makeEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "recall-skim-limits")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        return (kit, handle)
    }
}
