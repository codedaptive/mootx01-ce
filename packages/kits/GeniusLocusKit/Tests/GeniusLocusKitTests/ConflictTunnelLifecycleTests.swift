// ConflictTunnelLifecycleTests.swift
//
// DCP M5 — tunnel lifecycle, Swift leg. Mirrors the Rust coordinator
// tests one-for-one. Ledger cases: F14 (rejected tunnel; exact repeat
// suppressed), F15 (rejected tunnel; rule-version change → new
// instance), F21 (two conflicting controlled transcripts → one
// proposed contradicts tunnel end-to-end), F22 (later explicit
// replacement → HistoricalSuccession end-to-end).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
@testable import GeniusLocusKit

@Suite("Conflict tunnel lifecycle — typed proposals", .serialized)
struct ConflictTunnelLifecycleTests {

    static let now = Date(timeIntervalSince1970: 1_700_000_000)

    func openEstate(
        owner: String
    ) async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let creds = OwnerCredentials(ownerIdentifier: owner)
        _ = try await LocusKit.Estate.create(storage: storage, owner: creds, now: Self.now)
        let handle = try await kit.open(
            storage: storage, owner: creds,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.now)
        let estate = try await kit.estate(for: handle)
        return (kit, handle, estate)
    }

    /// Capture a transcript drawer and file its decisions.
    @discardableResult
    func fileTranscript(
        _ kit: GeniusLocusKit, _ handle: EstateHandle,
        content: String, transcript: String
    ) async throws -> (Drawer, MeetingDecisionCaptureReport) {
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: content,
            channel: .typed,
            room: "tunnel-lifecycle-tests",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "tunnel-lifecycle-tests",
            embeddingModelID: "test-model-v1",
            eventTime: Date(timeIntervalSince1970: 1_690_000_000)), now: Self.now)
        let report = try await kit.captureMeetingDecisions(
            in: handle, transcript: transcript,
            sourceDrawerID: drawer.id, now: Self.now)
        return (drawer, report)
    }

    /// Capture a drawer at `sensitivity` and file one employer claim from
    /// it. Both claims in a ceiling test share one event time, so the
    /// typed pair is concurrent (validity_overlap) and proves as a
    /// contradiction — which is the point: the gate must act on a finding
    /// the sweep genuinely proved, not on one it declined to prove.
    private func plantEmployerClaim(
        _ kit: GeniusLocusKit, _ handle: EstateHandle,
        content: String, employer: String,
        sensitivity: AdjectiveSensitivity
    ) async throws {
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: content,
            channel: .typed,
            room: "tunnel-lifecycle-tests",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "tunnel-lifecycle-tests",
            embeddingModelID: "test-model-v1",
            sensitivity: sensitivity,
            eventTime: Date(timeIntervalSince1970: 1_690_000_000)), now: Self.now)
        _ = try await kit.captureKGFact(
            handle, subject: "Sarah Chen C0", predicate: "Employer",
            object: employer, sourceDrawerID: drawer.id, now: Self.now)
    }

    /// Run one proposal pass over a proven employer contradiction whose
    /// two source drawers carry `a` and `b`, returning the report and the
    /// number of `contradicts` tunnels that actually reached the estate.
    func proposeForPair(
        owner: String, _ a: AdjectiveSensitivity, _ b: AdjectiveSensitivity
    ) async throws -> (ConflictTunnelProposalReport, Int) {
        let (kit, handle, estate) = try await openEstate(owner: owner)
        try await plantEmployerClaim(kit, handle, content: "Employer claim one.",
                                     employer: "Acme Robotics", sensitivity: a)
        try await plantEmployerClaim(kit, handle, content: "Employer claim two.",
                                     employer: "Beta Corp", sensitivity: b)
        let report = try await kit.proposeConflictTunnels(in: handle, now: Self.now)
        let persisted = try await estate.allTunnels()
            .filter { $0.kind == .contradicts }.count
        return (report, persisted)
    }

    /// F21 — two conflicting controlled transcripts produce EXACTLY ONE
    /// proposed contradicts tunnel; a second pass proposes nothing (the
    /// live tunnel suppresses).
}
