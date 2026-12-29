// EncodeDrainNearRealtimeTests.swift
//
// Eventual encode delivery under burst load, transient faults and mixed arrival
// order. The first test observes the encode queue settle through the read-only
// drainStatuses, without driving the drain, then checks Corpus BM25 recall; the
// other tests await queue settlement and verify every captured drawer. Every wait
// is a no-progress window that restarts while the encode stream advances: the
// first test's own stall check (`awaitBackgroundEncodeSettled`, in the support file), and
// `awaitEncodeDrain`'s `timeout`, which
// is documented as a no-progress window the content engine re-arms on progress
// (Intake/GeniusLocusKit+awaitEncodeDrain.swift, `awaitEncodeDrain`). A worker slowed by the saturated
// parallel package pass is waited out and only a stalled one fails. Nothing here
// asserts a latency: CPU scheduling is not a product delivery event.
//
// The burst case is in EncodeDrainNearRealtimeTests+Burst.swift, the transient-fault
// case in EncodeDrainNearRealtimeTests+AtLeastOnce.swift, the helpers (estate and request
// builders, the settle wait, the fault injector) in EncodeDrainNearRealtimeTestsSupport.swift.

import Testing
import Foundation
import LocusKit
@testable import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import SubstrateTypes
import QueueKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Encode drain — background delivery, load and sequence robustness")
struct EncodeDrainNearRealtimeTests {

    // MARK: - BACKGROUND DELIVERY

    /// The background poll worker makes a regular capture BM25-recallable without a drain call.
    @Test
    func regularCaptureRecallableInNearRealtimeWithoutDrainCall() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let content = "peregrine falcon stooping dive raptor velocity content"
        let drawer = try await kit.capture(handle, captureFrame(content), mode: .regular, now: Self.writeInstant)

        // The background worker must deliver it without a caller-driven drain:
        // the test only observes the queue settle, then recalls once. Wall-clock
        // latency is not asserted, because parallel CPU scheduling changes it
        // without changing whether delivery happened.
        try await awaitBackgroundEncodeSettled(kit, handle)
        let result = try await kit.recall(handle, hybridRequest(query: "falcon raptor velocity"), now: Self.writeInstant)
        #expect(result.hits.contains { $0.drawer?.id == drawer.id && $0.sources.contains(.corpusBM25) },
            "regular capture must become .corpusBM25-recallable via the background worker (no drain call)")
    }

    // MARK: - SEQUENCE (interleaved / out-of-order)

    /// Interleaved captures across two distinct topics arrive in mixed order;
    /// all become recallable under their own topic with NO caller-side ordering
    /// requirement. The queue claim order is HLC (capture instant), not arrival.
    @Test
    func interleavedCapturesAllRecallableNoOrderingRequirement() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        // Interleave topic A and topic B captures.
        var aIDs: [String] = []
        var bIDs: [String] = []
        for i in 0..<4 {
            if i.isMultiple(of: 2) {
                let d = try await kit.capture(
                    handle, captureFrame("alpha topic glacier tundra entry \(i)"),
                    mode: .regular, now: Self.writeInstant)
                aIDs.append(d.id)
            } else {
                let d = try await kit.capture(
                    handle, captureFrame("beta topic monsoon savanna entry \(i)"),
                    mode: .regular, now: Self.writeInstant)
                bIDs.append(d.id)
            }
        }

        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(300))

        let aResult = try await kit.recall(handle, hybridRequest(query: "glacier tundra alpha"), now: Self.writeInstant)
        let aRecalled = Set(aResult.hits.compactMap { $0.drawer?.id })
        for id in aIDs {
            #expect(aRecalled.contains(id), "every interleaved topic-A drawer must be recalled")
        }

        let bResult = try await kit.recall(handle, hybridRequest(query: "monsoon savanna beta"), now: Self.writeInstant)
        let bRecalled = Set(bResult.hits.compactMap { $0.drawer?.id })
        for id in bIDs {
            #expect(bRecalled.contains(id), "every interleaved topic-B drawer must be recalled")
        }
    }
}
