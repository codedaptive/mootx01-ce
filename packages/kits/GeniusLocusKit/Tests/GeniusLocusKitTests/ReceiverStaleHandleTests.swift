// ReceiverStaleHandleTests.swift
//
// The receiver's entry checks, in order: mount, limit, handle. A quiesced
// or draining estate throws `GeniusLocusKitError.estateQuiesced` from
// `reconcileDerivedArtifacts` (whatever its `limit`),
// `rewindDerivationAcceptance` and `acceptTransferredDerivation`. Then
// `reconcileDerivedArtifacts` checks its `limit` (1...256), so a bad limit
// throws `DerivationStoreError.invalid("invalid receiver limit")` on an open
// or a closed handle alike. Then a stale estate handle (closed, or never
// opened on the kit) is an error, not a wait: `reconcileDerivedArtifacts`,
// `rewindDerivationAcceptance` and `acceptTransferredDerivation` throw
// `GeniusLocusKitError.estateNotOpen` carrying the handle's estate UUID.
// Rust's port checks in the same order
// (rust/src/derivation_receiver/accept_received.rs, reconcile.rs).

import Testing
import Foundation
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Receiver entry checks: mount (estateQuiesced), then limit, then handle (estateNotOpen)")
struct ReceiverStaleHandleTests {
    enum Row: String, CaseIterable, CustomTestStringConvertible {
        case acceptOnClosedHandle
        case reconcileOnClosedHandle
        case rewindOnClosedHandle
        case acceptOnNeverOpenedHandle
        var testDescription: String { rawValue }
    }

    @Test("a stale handle is an estateNotOpen error", arguments: Row.allCases)
    func staleHandleThrowsEstateNotOpen(_ row: Row) async throws {
        let (opener, handle) = try await openBareEstate()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let policies = DerivationReceiverPolicies(accepted: [])
        let expected = GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        switch row {
        case .acceptOnClosedHandle:
            try await opener.close(handle)
            await #expect(throws: expected) {
                _ = try await opener.acceptTransferredDerivation(handle, resultID: "any-result",
                                                                 policies: policies, now: now)
            }
        case .reconcileOnClosedHandle:
            try await opener.close(handle)
            await #expect(throws: expected) {
                _ = try await opener.reconcileDerivedArtifacts(handle, now: now, policies: policies)
            }
        case .rewindOnClosedHandle:
            try await opener.close(handle)
            await #expect(throws: expected) {
                _ = try await opener.rewindDerivationAcceptance(handle)
            }
        case .acceptOnNeverOpenedHandle:
            // A second kit was never given this estate, so the handle is
            // one this kit never issued.
            let stranger = GeniusLocusKit()
            await #expect(throws: expected) {
                _ = try await stranger.acceptTransferredDerivation(handle, resultID: "any-result",
                                                                   policies: policies, now: now)
            }
            try await opener.close(handle)
        }
    }

    struct LimitRow: CustomTestStringConvertible, Sendable {
        let limit: Int
        let closeFirst: Bool
        var testDescription: String { "limit \(limit) on \(closeFirst ? "closed" : "open") handle" }
    }

    @Test("reconcile with a limit outside 1...256 is invalid, checked before the handle",
          arguments: [LimitRow(limit: 0, closeFirst: false),
                      LimitRow(limit: 257, closeFirst: false),
                      LimitRow(limit: 0, closeFirst: true)])
    func reconcileRejectsLimitBeforeHandle(_ row: LimitRow) async throws {
        let (opener, handle) = try await openBareEstate()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let policies = DerivationReceiverPolicies(accepted: [])
        if row.closeFirst { try await opener.close(handle) }
        await #expect(throws: DerivationStoreError.invalid("invalid receiver limit")) {
            _ = try await opener.reconcileDerivedArtifacts(handle, limit: row.limit, now: now, policies: policies)
        }
        if !row.closeFirst { try await opener.close(handle) }
    }

    struct QuiescedRow: CustomTestStringConvertible, Sendable {
        enum Verb: String, Sendable { case reconcile, rewind, accept }
        let verb: Verb
        let state: EstateMountState
        let limit: Int
        var testDescription: String { "\(verb.rawValue) on \(state) estate, limit \(limit)" }
    }

    @Test("a quiesced or draining estate throws estateQuiesced before the limit and handle checks",
          arguments: [QuiescedRow(verb: .reconcile, state: .quiesced, limit: 64),
                      QuiescedRow(verb: .reconcile, state: .quiesced, limit: 0),
                      QuiescedRow(verb: .reconcile, state: .draining, limit: 0),
                      QuiescedRow(verb: .rewind, state: .quiesced, limit: 64),
                      QuiescedRow(verb: .accept, state: .quiesced, limit: 64)])
    func quiescedEstateThrowsEstateQuiesced(_ row: QuiescedRow) async throws {
        let (opener, handle) = try await openBareEstate()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let policies = DerivationReceiverPolicies(accepted: [])
        if row.state == .draining {
            // `drain` passes through `.draining` with no suspension, so the test
            // hook holds the estate there; `close` also holds it there across
            // its suspensions (GeniusLocusKit+close.swift).
            await opener.forceMountState(.draining, for: handle)
        } else {
            try await opener.quiesce(handle)
        }
        await #expect(throws: GeniusLocusKitError.estateQuiesced(estateUUID: handle.estateUUID)) {
            switch row.verb {
            case .reconcile:
                _ = try await opener.reconcileDerivedArtifacts(handle, limit: row.limit, now: now, policies: policies)
            case .rewind:
                _ = try await opener.rewindDerivationAcceptance(handle)
            case .accept:
                _ = try await opener.acceptTransferredDerivation(handle, resultID: "any-result",
                                                                 policies: policies, now: now)
            }
        }
        try await opener.close(handle)
    }
}
