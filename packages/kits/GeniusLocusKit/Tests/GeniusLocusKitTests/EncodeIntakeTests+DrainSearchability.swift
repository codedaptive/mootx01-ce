// EncodeIntakeTests+DrainSearchability.swift
// EncodeIntakeTests: regular and impatient writes become searchable (suite declared in EncodeIntakeTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SynapseKit
import SubstrateTypes
import QueueKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension EncodeIntakeTests {
    // MARK: - THE KEY TEST: regular write → drain → semantic recall finds it

    /// A REGULAR write of a fresh drawer, then awaitEncodeDrain(), then a hybrid
    /// recall RETURNS that drawer via the BM25 (corpus) lane — i.e. semantic
    /// recall now works for normally-captured content. This is the lane that was
    /// DARK before the dual-path wiring.
    @Test
    func regularWriteBecomesSemanticallySearchableAfterDrain() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let content = "apple mango banana fruit recall semantic content"
        let drawer = try await kit.capture(handle, captureFrame(content), mode: .regular, now: Self.writeInstant)

        // Block until the encode worker has ingested the drawer into the Corpus.
        try await kit.awaitEncodeDrain(for: handle)

        let result = try await kit.recall(handle, hybridRequest(query: "fruit mango recall"), now: Self.writeInstant)

        // The drawer is returned...
        let hit = result.hits.first { $0.drawer?.id == drawer.id }
        let foundDrawer = try #require(
            hit, "regular-written drawer must be recalled after the encode queue drains")
        // ...AND it was found via the CORPUS BM25 lane — the previously-dark
        // semantic lane. This is the load-bearing assertion: capture content is
        // now BM25-searchable, not only Locus-structured-searchable.
        #expect(foundDrawer.sources.contains(.corpusBM25),
            "the drawer must surface via .corpusBM25 — the semantic lane lit by the encode worker; got \(foundDrawer.sources)")
    }

    // MARK: - IMPATIENT write → immediately searchable, no drain wait

    /// An IMPATIENT write returns and the drawer is IMMEDIATELY semantically
    /// searchable with NO drain wait — the inline encode (P6) ran before the
    /// write returned.
    @Test
    func impatientWriteIsImmediatelySearchable() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let content = "kingfisher heron osprey wading bird estuary content"
        let drawer = try await kit.capture(handle, captureFrame(content), mode: .impatient, now: Self.writeInstant)

        let result = try await kit.recall(handle, hybridRequest(query: "heron wading bird"), now: Self.writeInstant)

        let hit = result.hits.first { $0.drawer?.id == drawer.id }
        let foundDrawer = try #require(
            hit, "impatient-written drawer must be recalled immediately, with no drain wait")
        #expect(foundDrawer.sources.contains(.corpusBM25),
            "impatient drawer must surface via .corpusBM25 immediately; got \(foundDrawer.sources)")
    }

    // MARK: - awaitEncodeDrain returns promptly on an empty queue

    /// awaitEncodeDrain() returns promptly when the queue is empty and does not
    /// hang when there is nothing to drain.
    @Test
    func awaitEncodeDrainReturnsPromptlyWhenEmpty() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        // No writes — the encode queue is empty. awaitEncodeDrain must return
        // quickly without hanging or timing out.
        let start = ContinuousClock.now
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(5))
        let elapsed = ContinuousClock.now - start
        #expect(elapsed < .seconds(1),
            "awaitEncodeDrain on an empty queue must return promptly, took \(elapsed)")
    }

    // MARK: - Regular vs impatient agree on the final searchable state

    /// After draining, a regular-written drawer and an impatient-written drawer
    /// are both semantically recallable — the two paths converge on the same
    /// lit-lane end state.
    @Test
    func regularAndImpatientConvergeOnSearchableState() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let regular = try await kit.capture(
            handle, captureFrame("tungsten molybdenum refractory metal alloy"),
            mode: .regular, now: Self.writeInstant)
        let impatient = try await kit.capture(
            handle, captureFrame("tungsten carbide cutting tool tip industrial"),
            mode: .impatient, now: Self.writeInstant)

        try await kit.awaitEncodeDrain(for: handle)

        let result = try await kit.recall(handle, hybridRequest(query: "tungsten metal"), now: Self.writeInstant)
        let ids = Set(result.hits.compactMap { $0.drawer?.id })
        #expect(ids.contains(regular.id),
            "regular-written drawer must be searchable after drain")
        #expect(ids.contains(impatient.id),
            "impatient-written drawer must be searchable")
    }
}
