// FactExtractionDutyTests+Pins.swift
// FactExtractionDutyTests: held output pinned to its policy and pin restarts (suite declared in FactExtractionDutyTests.swift).

import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Testing
@_spi(Testing) @testable import GeniusLocusKit

extension FactExtractionDutyTests {
    /// A two-window source whose fact sits in the first window, and an
    /// extractor that answers the fact window with the birthday on its first
    /// `answering` calls and with nothing after. Returns the fact-window calls.
    private func twoWindowSource(_ kit: GeniusLocusKit, _ handle: EstateHandle, recipe: String,
                                 answering: Int = .max) async throws -> (Drawer, Tally) {
        let drawer = try await capture(kit, handle, content: Self.twoWindowText)
        return (drawer, try await activateTwoWindowExtractor(kit, handle, recipe: recipe, answering: answering))
    }

    /// Every kind of inference output (cursor, staged facts, typed coverage,
    /// partial ranges and candidates, untyped candidates) counts as held on its
    /// own; end to end, untyped candidates kept with the cursor rewound (the
    /// shape a typed partial-pass retry leaves) stay pinned to their policy.
    @Test("output held with the cursor rewound (a typed partial-pass retry) stays pinned to its policy")
    func heldOutputWithARewoundCursorIsPinned() async throws {
        var progress = FactExtractionProgress(sourceID: "s", sourceDigest: "d", recipeID: "r", contentKind: 0, maximumCharacters: 1)
        #expect(!progress.holdsInferenceOutput)
        progress.nextStart = 1
        #expect(progress.holdsInferenceOutput, "a cursor past byte zero")
        progress.nextStart = 0; progress.readyToPublish = true
        #expect(progress.holdsInferenceOutput, "staged facts")
        progress.readyToPublish = false
        progress.typed = TypedFactProgress(coveredRanges: [SourceByteRange(start: 0, end: 1)])
        #expect(progress.holdsInferenceOutput, "coverage kept across a partial-pass retry is held output")
        // Each term counts on its own.
        progress.typed = TypedFactProgress(partialRangesByShape: ["shape": [SourceByteRange(start: 0, end: 1)]])
        #expect(progress.holdsInferenceOutput, "partial ranges kept across a retry")
        let raw = FactCandidate(subject: "Ada", predicate: "birthday_on", object: "June 20",
            evidenceQuote: "Ada's birthday is June 20", confidence: 0.99)
        guard case .accepted(let value) = CanonicalFactNormalizer.normalize(.init(candidate: raw)) else {
            Issue.record("the fixture candidate normalizes"); return
        }
        let grounded = GroundedFactCandidate(subject: raw.subject, predicate: raw.predicate, object: raw.object,
            evidenceQuote: raw.evidenceQuote, evidenceSpan: FactSourceSpan(start: 0, end: 25, startUTF8Byte: 0, endUTF8Byte: 25),
            confidence: raw.confidence, assertionKind: .asserted, searchAliases: [], searchProjection: "")
        progress.typed = TypedFactProgress(candidates: [TypedFactCandidate(candidate: grounded, canonicalValue: value)])
        #expect(progress.holdsInferenceOutput, "typed candidates kept across a retry")
        progress.typed = nil; progress.candidates = [grounded]
        #expect(progress.holdsInferenceOutput, "untyped candidates")
        let (kit, handle) = try await openEstate(owner: "held-output-pin")
        // The model answers the birthday only on its first call.
        let (drawer, factCalls) = try await twoWindowSource(kit, handle, recipe: "held-output-pin", answering: 1)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).factsFiled == 0)
        // A partial-pass retry's shape: cursor rewound, candidates kept.
        try await seedCheckpoint(kit, handle, sourceID: drawer.id) { $0.nextStart = 0; $0.nextStartUTF8Byte = 0 }
        try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .correctSensitivity(.elevated)), now: now)
        _ = try await kit.payDutyUntilSettled(.factExtraction, in: handle, now: now.addingTimeInterval(1))
        #expect(await factCalls.count >= 2)
        #expect(try await kit.estate(for: handle).kgFacts(sourceDrawerIDEq: drawer.id).isEmpty,
            "a candidate inferred under the old policy is never published under the new one")
    }

    @Test("an in-flight checkpoint without a pin restarts rather than adopting this run's policy")
    func anUnpinnedInFlightCheckpointRestarts() async throws {
        let (kit, handle) = try await openEstate(owner: "unpinned-restart")
        let (drawer, factCalls) = try await twoWindowSource(kit, handle, recipe: "unpinned-restart")
        #expect(try await kit.runFactExtractionBatch(handle, now: now).factsFiled == 0)
        // A checkpoint written before the pin existed.
        try await seedCheckpoint(kit, handle, sourceID: drawer.id) { $0.sourceAccess = nil; $0.sourceProvenance = nil }
        let second = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(second.factsFiled == 0 && second.chunksProcessed == 1)
        #expect(await factCalls.count == 2, "inference restarted at byte zero")
    }

    @Test("a pin restart keeps the source's backoff")
    func aPinRestartKeepsTheBackoff() async throws {
        let (kit, handle) = try await openEstate(owner: "pin-restart-backoff")
        let (drawer, factCalls) = try await twoWindowSource(kit, handle, recipe: "pin-restart-backoff")
        #expect(try await kit.runFactExtractionBatch(handle, now: now).factsFiled == 0)
        let later = now.addingTimeInterval(10_000).timeIntervalSince1970
        try await seedCheckpoint(kit, handle, sourceID: drawer.id) { $0.nextAttemptAt = later }
        try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .correctSensitivity(.elevated)), now: now)
        let second = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(second.chunksProcessed == 0 && second.factsFiled == 0)
        #expect(await factCalls.count == 1, "a backed-off source is not re-inferred early")
    }

    @Test("a pin restart keeps another worker's lease")
    func aPinRestartKeepsTheLease() async throws {
        let (kit, handle) = try await openEstate(owner: "pin-restart-lease")
        let (drawer, factCalls) = try await twoWindowSource(kit, handle, recipe: "pin-restart-lease")
        #expect(try await kit.runFactExtractionBatch(handle, now: now).factsFiled == 0)
        let held = now.addingTimeInterval(10_000).timeIntervalSince1970
        try await seedCheckpoint(kit, handle, sourceID: drawer.id) { $0.leaseUntil = held; $0.leaseToken = "other-worker" }
        try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .correctSensitivity(.elevated)), now: now)
        let second = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(second.chunksProcessed == 0 && second.factsFiled == 0)
        #expect(await factCalls.count == 1, "a leased source is not claimed from its holder")
        #expect(try await checkpoint(kit, handle, sourceID: drawer.id)?.leaseToken == "other-worker")
    }
}
