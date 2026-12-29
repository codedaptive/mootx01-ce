// ConflictTunnelLifecycleTests+Proposals.swift
// ConflictTunnelLifecycleTests: proposal, rejection durability and decline-history cases (F14, F15, F21) (suite declared in ConflictTunnelLifecycleTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
@testable import GeniusLocusKit

extension ConflictTunnelLifecycleTests {

    @Test func f21ConflictingTranscriptsProposeOneTunnel() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "tunnel-f21")
        try await fileTranscript(kit, handle, content: "Monday meeting.",
            transcript: "Decision: project-phoenix.launch_date = 2026-09-15")
        try await fileTranscript(kit, handle, content: "Thursday meeting.",
            transcript: "Decision: project-phoenix.launch_date = 2026-10-01")

        let first = try await kit.proposeConflictTunnels(in: handle, now: Self.now)
        #expect(first.sweep.counts.provenContradiction == 1)
        #expect(first.proposedTunnelIDs.count == 1)
        #expect(first.suppressed == 0)
        let tunnels = try await estate.allTunnels().filter { $0.kind == .contradicts }
        #expect(tunnels.count == 1)
        #expect(tunnels.first?.lifecycle == .proposed)
        #expect(tunnels.first?.label.hasPrefix("dcp: dim.decision.launch_date@1") == true)

        let second = try await kit.proposeConflictTunnels(in: handle, now: Self.now)
        #expect(second.proposedTunnelIDs.isEmpty)
        #expect(second.suppressed == 1)
    }

    /// F14/F15 — a WITHDRAWN typed proposal suppresses the exact
    /// rule@version repeat; an older-version rejection does not.
    @Test func f14f15RejectionDurabilityAndVersionRenewal() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "tunnel-f14")
        let (drawerA, _) = try await fileTranscript(kit, handle,
            content: "Meeting A.",
            transcript: "Decision: project-phoenix.launch_date = 2026-09-15")
        let (drawerB, _) = try await fileTranscript(kit, handle,
            content: "Meeting B.",
            transcript: "Decision: project-phoenix.launch_date = 2026-10-01")

        // Plant a WITHDRAWN typed rejection at the CURRENT rule version.
        let names = try await estate.resolveNodeNames(
            parentNodeIds: [drawerA.parentNodeId, drawerB.parentNodeId])
        let aNames = try #require(names[drawerA.parentNodeId])
        let bNames = try #require(names[drawerB.parentNodeId])
        func plantWithdrawn(label: String) async throws {
            _ = try await estate.capture(TunnelCaptureFrame(
                sourceWing: aNames.wing, sourceRoom: aNames.room,
                targetWing: bNames.wing, targetRoom: bNames.room,
                label: label,
                addedBy: "tunnel-lifecycle-tests",
                sourceDrawerId: drawerA.id,
                targetDrawerId: drawerB.id,
                kind: .contradicts,
                originClass: .derived,
                lifecycle: .withdrawn), now: Self.now)
        }
        try await plantWithdrawn(label: "dcp: dim.decision.launch_date@1 result=old")

        // F14: exact rule@version repeat stays rejected.
        let suppressedPass = try await kit.proposeConflictTunnels(in: handle, now: Self.now)
        #expect(suppressedPass.proposedTunnelIDs.isEmpty)
        #expect(suppressedPass.suppressed == 1)

        // F15: rewrite history so the rejection is an OLDER version —
        // fresh estate, older-version withdrawn tunnel, then propose.
        let (kit2, handle2, estate2) = try await openEstate(owner: "tunnel-f15")
        let (a2, _) = try await fileTranscript(kit2, handle2,
            content: "Meeting A.",
            transcript: "Decision: project-phoenix.launch_date = 2026-09-15")
        let (b2, _) = try await fileTranscript(kit2, handle2,
            content: "Meeting B.",
            transcript: "Decision: project-phoenix.launch_date = 2026-10-01")
        let names2 = try await estate2.resolveNodeNames(
            parentNodeIds: [a2.parentNodeId, b2.parentNodeId])
        let an2 = try #require(names2[a2.parentNodeId])
        let bn2 = try #require(names2[b2.parentNodeId])
        _ = try await estate2.capture(TunnelCaptureFrame(
            sourceWing: an2.wing, sourceRoom: an2.room,
            targetWing: bn2.wing, targetRoom: bn2.room,
            label: "dcp: dim.decision.launch_date@0 result=ancient",
            addedBy: "tunnel-lifecycle-tests",
            sourceDrawerId: a2.id,
            targetDrawerId: b2.id,
            kind: .contradicts,
            originClass: .derived,
            lifecycle: .withdrawn), now: Self.now)
        let renewal = try await kit2.proposeConflictTunnels(in: handle2, now: Self.now)
        #expect(renewal.proposedTunnelIDs.count == 1)
        #expect(renewal.suppressed == 0)
    }

    /// R-126 — a stored `tunnel_lifecycle` raw outside the declared four
    /// (4-7) reads as WITHDRAWN through the reader, so the tunnel settles as a
    /// DECLINE: it is part of rejection history and can suppress a renewal,
    /// and is never replayed as a live (Existing) pair. Raw 3 (declared
    /// withdrawn) is the control that must behave exactly like 4-7; raw 1
    /// (proposed) is the live control.
    ///
    /// The older-version label (`@0`) is the not-live discriminator: a decline
    /// at an older rule version never suppresses, so the pair proposes; a live
    /// pair suppresses it. The current-version label (`@1`) shows the decline
    /// can suppress a renewal. Typed decode runs after the proposal pass and
    /// checks that neither decode nor the pass rewrote the stored bitmap or
    /// its lifecycle raw. The Rust port runs the same fixture and expectations
    /// (`conflict_tunnel_rejection_history_reads_undeclared_lifecycle_as_withdrawn`).
    @Test("tunnel_lifecycle raw 3-7 settles as a decline, raw 1 is live",
          arguments: [1, 3, 4, 5, 6, 7], [
        "dcp: dim.decision.launch_date@0 result=ancient",
        "dcp: dim.decision.launch_date@1 result=old"
    ])
    func rejectionHistoryReadsUndeclaredLifecycleAsWithdrawn(
        raw: Int, label: String
    ) async throws {
        let (kit, handle, estate) = try await openEstate(owner: "tunnel-raw-\(raw)-\(label)")
        let storage = try #require(await kit.storages[handle])
        let (a, _) = try await fileTranscript(kit, handle, content: "Meeting A.",
            transcript: "Decision: project-phoenix.launch_date = 2026-09-15")
        let (b, _) = try await fileTranscript(kit, handle, content: "Meeting B.",
            transcript: "Decision: project-phoenix.launch_date = 2026-10-01")
        let names = try await estate.resolveNodeNames(parentNodeIds: [a.parentNodeId, b.parentNodeId])
        let an = try #require(names[a.parentNodeId])
        let bn = try #require(names[b.parentNodeId])
        let planted = try await estate.capture(TunnelCaptureFrame(
            sourceWing: an.wing, sourceRoom: an.room,
            targetWing: bn.wing, targetRoom: bn.room,
            label: label, addedBy: "tunnel-lifecycle-tests",
            sourceDrawerId: a.id, targetDrawerId: b.id,
            kind: .contradicts, originClass: .derived, lifecycle: .withdrawn), now: Self.now)
        // Replace only lifecycle bits 3–5 so the production row decoder sees
        // the reserved raw without changing the tunnel's other attributes.
        let operational = (planted.operationalBitmap & ~(Int64(0b111) << 3)) | (Int64(raw) << 3)
        let updated = try await storage.rowStore.update(
            table: "tunnels", values: ["operationalBitmap": .bitmap(operational)],
            where: .eq(Column(table: "tunnels", name: "id"), .text(planted.id)))
        #expect(updated == 1)

        let report = try await kit.proposeConflictTunnels(in: handle, now: Self.now)
        let renews = raw != 1 && label == "dcp: dim.decision.launch_date@0 result=ancient"
        #expect(report.sweep.counts.provenContradiction == 1)
        #expect(report.proposedTunnelIDs.count == (renews ? 1 : 0), "raw=\(raw), label=\(label)")
        #expect(report.suppressed == (renews ? 0 : 1), "raw=\(raw), label=\(label)")

        let tunnels = try await estate.allTunnels()
        let decoded = try #require(tunnels.first { $0.id == planted.id })
        #expect(decoded.lifecycle == (raw == 1 ? TunnelLifecycle.proposed : .withdrawn))
        // Neither decode nor proposal filing may normalize the stored raw.
        #expect(decoded.operationalBitmap == operational)
        #expect((decoded.operationalBitmap >> 3) & 0b111 == Int64(raw))
    }

    /// A withdrawn LEXICAL (hunter) tunnel does not suppress a typed
    /// proof — a rejected textual guess is not a rejected proof.
    @Test func withdrawnLexicalTunnelDoesNotSuppressTypedProof() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "tunnel-lexical")
        let (a, _) = try await fileTranscript(kit, handle,
            content: "Meeting A.",
            transcript: "Decision: project-phoenix.launch_date = 2026-09-15")
        let (b, _) = try await fileTranscript(kit, handle,
            content: "Meeting B.",
            transcript: "Decision: project-phoenix.launch_date = 2026-10-01")
        let names = try await estate.resolveNodeNames(
            parentNodeIds: [a.parentNodeId, b.parentNodeId])
        let an = try #require(names[a.parentNodeId])
        let bn = try #require(names[b.parentNodeId])
        _ = try await estate.capture(TunnelCaptureFrame(
            sourceWing: an.wing, sourceRoom: an.room,
            targetWing: bn.wing, targetRoom: bn.room,
            label: "hunter: numeric_divergence score=0.9",
            addedBy: "contradiction-hunter",
            sourceDrawerId: a.id,
            targetDrawerId: b.id,
            kind: .contradicts,
            originClass: .derived,
            lifecycle: .withdrawn), now: Self.now)
        let pass = try await kit.proposeConflictTunnels(in: handle, now: Self.now)
        #expect(pass.proposedTunnelIDs.count == 1)
    }
}
