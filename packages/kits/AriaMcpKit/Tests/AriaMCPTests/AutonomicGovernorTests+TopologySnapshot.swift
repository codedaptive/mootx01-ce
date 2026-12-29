// AutonomicGovernorTests+TopologySnapshot.swift: the topology snapshot duty: cadence,
// payload shape, determinism, the dirty token and fingerprint delivery.

import Testing
import Foundation
import CognitionKit
import GeniusLocusKit
import LatticeLib
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import AriaMCPTestSupport
@testable import AriaMCP

extension AutonomicGovernorTests {
    // MARK: - § 5 — Topology snapshot duty

    @Test func topologySnapshotFiredOnFirstTick() async throws {
        // topologyCadenceMs: 0 → fires on every tick.
        // topologyHandler captures calls; first tick must produce topologySnapshotFired = true.
        let (kit, handle) = try await makeGovernorEstate()
        let counter = CallCounter()
        let governor = AutonomicGovernor(
            kit: kit,
            handle: handle,
            topologyCadenceMs: 0,
            topologyHandler: { _, _, _, _ in await counter.increment() },
            poolDirectory: nil,
            poolTableArtifactURL: nil
        )
        let report = await governor.tick(now: Date(timeIntervalSince1970: 8_000_000))
        #expect(report.topologySnapshotFired)
    }

    @Test func topologySnapshotRespectsInterval() async throws {
        // Default 300 000 ms cadence — a second tick within the same second must NOT fire.
        let (kit, handle) = try await makeGovernorEstate()
        let governor = AutonomicGovernor(
            kit: kit,
            handle: handle,
            topologyCadenceMs: 300_000,
            topologyHandler: { _, _, _, _ in },
            poolDirectory: nil,
            poolTableArtifactURL: nil
        )
        let t0 = Date(timeIntervalSince1970: 9_000_000)
        let first = await governor.tick(now: t0)
        #expect(first.topologySnapshotFired)             // nil → fires immediately

        let early = await governor.tick(now: t0.addingTimeInterval(299))
        #expect(!early.topologySnapshotFired)            // 299 s < 300 s → skip

        let due = await governor.tick(now: t0.addingTimeInterval(300))
        #expect(due.topologySnapshotFired)               // 300 s elapsed → fires
    }

    @Test func topologySnapshotDutyProducesValidPayload() async throws {
        // Static duty called directly. With an empty estate the payload must be
        // decodable and carry structurePending = false and a non-empty generatedTs.
        let (kit, handle) = try await makeGovernorEstate()
        let now = Date(timeIntervalSince1970: 10_000_000)

        let capture = DataCapture()
        _ = try await AutonomicGovernor.topologySnapshotDuty(
            kit: kit,
            handle: handle,
            now: now
        ) { _, _, data, _ in await capture.set(data) }

        let data = try #require(await capture.value, "handler must be called with non-nil data")
        // Decode just enough to verify the wire shape.
        let decoded = try JSONDecoder().decode(TopologySnapshotWireShape.self, from: data)
        #expect(!decoded.structurePending)
        #expect(!decoded.generatedTs.isEmpty)
    }

    @Test func topologySnapshotMapsClassificationEdgesToPublicWireType() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        for content in ["classification-edge-alpha", "classification-edge-beta"] {
            _ = try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "gov-test",
                latticeAnchor: .udc("362.4"),
                addedBy: "test", embeddingModelID: "test-model-v1"), now: pinnedCaptureInstant)
        }
        let capture = DataCapture()
        _ = try await AutonomicGovernor.topologySnapshotDuty(
            kit: kit, handle: handle,
            now: Date(timeIntervalSince1970: 10_000_100)
        ) { _, _, data, _ in await capture.set(data) }

        let data = try #require(await capture.value)
        let body = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        let edges = try #require(body["edges"] as? [[String: Any]])
        let edgeTypes = edges.compactMap { $0["edgeType"] as? String }
        #expect(edgeTypes.contains("nmf_bond"))
        #expect(!edgeTypes.contains("lattice"))
    }

    @Test func topologySnapshotDutyIsPayloadDeterministic() async throws {
        // Same estate + same now must produce byte-identical JSON payloads.
        // This verifies that no internal clock or UUID is embedded in the encoding.
        let (kit, handle) = try await makeGovernorEstate()
        let now = Date(timeIntervalSince1970: 11_000_000)

        let capture1 = DataCapture()
        let capture2 = DataCapture()

        _ = try await AutonomicGovernor.topologySnapshotDuty(kit: kit, handle: handle, now: now) {
            _, _, d, _ in await capture1.set(d)
        }
        _ = try await AutonomicGovernor.topologySnapshotDuty(kit: kit, handle: handle, now: now) {
            _, _, d, _ in await capture2.set(d)
        }

        let a = try #require(await capture1.value)
        let b = try #require(await capture2.value)
        #expect(a == b, "Same estate + same now must produce byte-identical payload")
    }

    @Test func topologySnapshotDutySkipsWhenInputUnchanged() async throws {
        // Dirty token: an unchanged estate between cadences must skip the
        // compute/encode/write — the handler fires once, not twice — and the
        // second call returns a token equal to the first.
        let (kit, handle) = try await makeGovernorEstate()
        let counter = CallCounter()
        let snapshotLoads = CallCounter()

        let token1 = try await AutonomicGovernor.topologySnapshotDuty(
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 12_000_000)
        ) { _, _, _, _ in await counter.increment() }
        let token2 = try await AutonomicGovernor.topologySnapshotDuty(
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 12_000_300),
            previousFingerprint: token1.fingerprint,
            previousSnapshotLoader: {
                await snapshotLoads.increment()
                return nil
            }
        ) { _, _, _, _ in await counter.increment() }

        #expect(token1 == token2, "Unchanged estate must yield an identical dirty token")
        #expect(await counter.count == 1, "Handler must not fire on the skipped cadence")
        #expect(await snapshotLoads.count == 0, "Skipped cadence must not load the prior snapshot")
    }

    @Test func topologySnapshotDutyRecomputesWhenEstateChanges() async throws {
        // A capture between cadences changes the dirty token and re-fires
        // the handler.
        let (kit, handle) = try await makeGovernorEstate()
        let counter = CallCounter()

        let token1 = try await AutonomicGovernor.topologySnapshotDuty(
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 13_000_000)
        ) { _, _, _, _ in await counter.increment() }

        _ = try await kit.capture(handle, CaptureFrame(
            content: "dirty-check wake", channel: .typed, room: "gov-test",
            latticeAnchor: .udc("510"),
            addedBy: "test", embeddingModelID: "test-model-v1"), now: pinnedCaptureInstant)

        let token2 = try await AutonomicGovernor.topologySnapshotDuty(
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 13_000_300),
            previousFingerprint: token1.fingerprint
        ) { _, _, _, _ in await counter.increment() }

        #expect(token1 != token2, "A new capture must change the dirty token")
        #expect(await counter.count == 2, "Handler must re-fire after an estate change")
    }

    @Test func topologyPayloadExcludesTokenFieldsButFingerprintIsDelivered() async throws {
        // The duty delivers a stable topology fingerprint as the handler's
        // 4th argument so the host persists it beside the snapshot (enabling the
        // post-restart skip). Two things must hold:
        //   1. The fingerprint IS delivered (non-empty, equals the returned token's
        //      fingerprint) — the host needs it to persist.
        //   2. The fingerprint and its inputs digest are NOT embedded in the served
        //      payload JSON (3rd arg) — /api/graph serves the snapshot wire shape
        //      verbatim, which carries no token fields.
        let (kit, handle) = try await makeGovernorEstate()
        // Non-empty estate so the order-independent inputs digest is a large,
        // stable value (an empty estate digests to 0, which would trivially appear
        // in any payload — a false positive).
        _ = try await kit.capture(handle, CaptureFrame(
            content: "fingerprint-delivery probe", channel: .typed, room: "gov-test",
            latticeAnchor: .udc("510"),
            addedBy: "test", embeddingModelID: "test-model-v1"), now: pinnedCaptureInstant)
        let sink = DataCapture()
        let fingerprintSink = StringCapture()

        let token = try await AutonomicGovernor.topologySnapshotDuty(
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 15_000_000)
        ) { _, _, data, fingerprint in
            await sink.set(data)
            await fingerprintSink.set(fingerprint)
        }

        // The digest must be non-trivial for the substring check to be meaningful.
        #expect(token.inputsDigest != 0, "Probe estate must produce a non-trivial inputs digest")

        // (1) The fingerprint is delivered for persistence.
        let deliveredFingerprint = try #require(await fingerprintSink.value)
        #expect(!deliveredFingerprint.isEmpty, "Handler must receive a non-empty fingerprint")
        #expect(deliveredFingerprint == token.fingerprint,
                "Delivered fingerprint must equal the returned token's fingerprint")

        // (2) The served payload is the topology wire shape only — no token fields.
        let body = try #require(await sink.value)
        let json = String(decoding: body, as: UTF8.self)
        #expect(!json.contains("inputsDigest"), "Token field name must not appear in served payload")
        #expect(!json.contains("\(token.inputsDigest)"),
                "Inputs digest must never be written into the served payload JSON")
        #expect(!json.contains(deliveredFingerprint),
                "Fingerprint must travel as a separate column, not embedded in the payload JSON")
        // What SHOULD be in the payload: the topology wire shape.
        #expect(json.contains("structurePending"), "Served payload must be the topology snapshot")
    }
}

// MARK: - Test helper types

/// Minimal wire shape decoder for topology snapshot payload tests.
private struct TopologySnapshotWireShape: Decodable {
    let structurePending: Bool
    let generatedTs: String
}

/// Actor-isolated data capture. Thread-safe for @Sendable handler closures.
private actor DataCapture {
    private(set) var value: Data? = nil
    func set(_ data: Data) { value = data }
}

/// Actor-isolated string capture. Thread-safe for @Sendable handler closures.
/// Captures the topology fingerprint delivered as the handler's 4th argument.
private actor StringCapture {
    private(set) var value: String? = nil
    func set(_ s: String) { value = s }
}
