// LANFederationConformanceTests.swift — ConvergenceKitFederationTests
//
// On-demand federation conformance suite, aggregator. The LAN federation contract names
// six negative conformance rows. This file:
//
//   1. Documents all six rows with the test function that satisfies each.
//   2. Contains an aggregator test that compiles the conformance surface and spot-checks
//      the key types, so API drift is caught at CI time.
//   3. Row 3 is proved at the LANRelay inbox by the kit test named under Row 3 below: it checks
//      the outbound authoriser's verdict, not filtering by the application's
//      storage wrapper.
//
// ───────────────────────────────────────────────────────────────────────────────
// Conformance Row → Test Mapping
// ───────────────────────────────────────────────────────────────────────────────
//
// Row 1 — TXT no-content-bytes
//   Decision doc: "Discovery TXT record contains no content-derived bytes
//                  (negative test: fingerprint only)."
//   Tests:
//     LANDiscoveryTXTNegativeTests.txtRecordHasExactlyFourKeys
//       file: LAN/LANDiscoveryTXTNegativeTests.swift
//       asserts: encode() returns exactly {"fp","n","v","p"} — no other keys
//     LANDiscoveryTXTNegativeTests.fingerprintDerivedFromKeyNotContent
//       file: LAN/LANDiscoveryTXTNegativeTests.swift
//       asserts: fp equals lanFingerprintFromPublicKey(publicKey), not content bytes
//     LANDiscoveryLifecycleTests.startDiscoveryAdvertisesCorrectTXTRecord
//       file: LAN/LANDiscoveryLifecycleTests.swift
//       asserts: advertised TXT has exactly four keys
//
// Row 2 — Session-end determinism
//   Decision doc: "Session end is deterministic: no outbound entry created after
//                  End Session lands in any relay (extends I-2/I-10 style tests)."
//   Test:
//     LANRelayCloseChannelTests.queuedEntryAfterChannelClose(close:)
//       file: LAN/LANRelayCloseChannelTests.swift
//       asserts: after closeChannel(), push reports 0, the peer inbox is empty,
//                and the queued entry remains; the open-channel control reports 1,
//                delivers one envelope and empties the outbox.
//   Note: The test checks the outbox before closing, so the empty inbox assertion
//   is not vacuous. It does not enqueue an entry after the channel closes.
//
// Row 3 — Ceiling holds on LANRelay
//   Decision doc: "Ceiling holds across sessions: above-ceiling rows never reach
//                  a LANRelay inbox."
//   Test:
//     LANRelayOutboundCeilingTests.authorizerWithholdsAboveCeilingFromLANInbox()
//       file: LAN/LANRelayOutboundCeilingTests.swift
//       asserts: a test authoriser denies an above-ceiling sensitivity; after
//                observer drain only the at-ceiling row is in the outbox. Push
//                reports 1 and delivers one envelope to the peer inbox. After
//                pull, the peer holds the at-ceiling row, not the above-ceiling row.
//   Note: This proves the authoriser verdict at the relay inbox, not
//   SensitivityFilteredStorage.
//
// Row 4 — SAS mismatch refusal
//   Decision doc: "Pairing over LANRelay refuses on SAS mismatch..."
//   Test:
//     QRPairingCoordinatorTests.sasMismatchNoPersistedPeer (QR-2)
//       file: MootGatewayTests/Federation/QRPairingCoordinatorTests.swift
//       asserts: when ephemeral key is tampered by MITM, sasA ≠ sasB AND
//                _fed_peers remains empty on both sides (no write occurs)
//   Note: The row requires that a mismatched SAS does not write _fed_peers.
//   QR-2 proves this: confirmSAS() is never called when SAS mismatches, and
//   the test explicitly checks fedPeersCount == 0 on both sides post-ceremony.
//
// Row 5 — Tampered proposal refusal
//   Decision doc: "...and on tampered proposal."
//   Tests:
//     QRPairingCoordinatorTests.tamperedProposalSignatureRejected (QR-3)
//       file: MootGatewayTests/Federation/QRPairingCoordinatorTests.swift
//       asserts: tampered proposalSignature throws PairingError.authenticationFailed AND
//                _fed_peers empty on both sides (no peer persisted)
//     FederationPairingTests.tamperedProposalRejected
//       file: ConvergenceKitFederationTests/FederationPairingTests+HandshakeValidation.swift
//       asserts: acceptPairingProposal with wrong-key signature throws
//                SyncError.authenticationFailed (engine-level gate)
//
// Row 6 — TLS refused on unknown key
//   Decision doc: "LANRelay passes RelayConformanceTests unmodified."
//                 (Row 6 is the LANRelay-specific TLS identity-pinning negative test.)
//   Test:
//     LANRelayConformanceTests.tlsRefusedOnUnknownKey
//       file: Relay/LANRelayConformanceTests.swift
//       asserts: FakeLANRelayTransport(knownPeers:[knownKey]) throws
//                SyncError.peerUnreachable when send() targets an unknown peer key
//   Note: FakeLANRelayTransport's knownPeers gate simulates the production
//   NWParameters custom TLS verifier that rejects certs whose Ed25519 fingerprint
//   is not in _fed_peers. The negative test asserts that a send to an unrecognized
//   peer key throws peerUnreachable, proving that LANRelay does not deliver to
//   unknown keys.
//
// ───────────────────────────────────────────────────────────────────────────────

import Testing
import Foundation
@testable import ConvergenceKitFederation

// MARK: - Conformance Suite Aggregator

/// Aggregator suite for the Federation conformance manifest.
///
/// This suite does not duplicate the substantive tests. They live in the files
/// named above. It exists to:
///   (a) Document the six-row conformance map in a single canonical location.
///   (b) Compile a smoke-check against the current ConvergenceKitFederation API,
///       so that API drift (renaming, removal, or signature change of the types the
///       conformance rows depend on) is caught at CI time, not at merge review.
@Suite("F1 Federation Conformance — aggregator and API smoke-check (FED-OD-7)")
struct LANFederationConformanceSuite {

    /// Conformance API smoke-check.
    ///
    /// Verifies that the types and APIs the six conformance rows depend on are
    /// present and well-typed in the current build. Does NOT duplicate the
    /// substantive assertions in the referenced tests.
    ///
    /// If this test fails to compile, an API the conformance suite depends on
    /// has drifted. Update the tests in the referenced files and amend the
    /// decision doc entries to name the updated test functions.
    @Test("conformance surface compiles: six-row API smoke-check (FED-OD-7)")
    func conformanceSurfaceCompiles() throws {
        // ── Row 1: TXT no-content-bytes ──────────────────────────────────────
        // LANFederationTXTRecord.encode() must return [String: String].
        // LANDiscoveryTXTNegativeTests.txtRecordHasExactlyFourKeys asserts the key set.
        let record = LANFederationTXTRecord(
            fingerprint: "aabbccdd11223344",
            displayName: "smoke-check estate",
            protocolVersion: "1",
            relayPort: 4343
        )
        let encoded: [String: String] = record.encode()
        // Exact-key-set assertion is in the canonical test; here just verify the type.
        let _ = encoded

        // lanFingerprintFromPublicKey is the key-derivation function the TXT fp uses.
        // LANDiscoveryTXTNegativeTests.fingerprintDerivedFromKeyNotContent asserts
        // it takes publicKey bytes, NOT content bytes.
        let sampleKey = Data(repeating: 0xAB, count: 32)
        let fp = lanFingerprintFromPublicKey(sampleKey)
        #expect(fp.count == 16, "fingerprint must be 16 hex characters")

        // ── Row 6: TLS refused on unknown key ────────────────────────────────
        // FakeLANRelayTransport(knownPeers:) is the simulation seam for the TLS
        // identity-pinning gate. LANRelayConformanceTests.tlsRefusedOnUnknownKey
        // uses this constructor with a restricted set to assert peerUnreachable.
        let knownKey = Data(repeating: 0x01, count: 32)
        let restrictedTransport = FakeLANRelayTransport(knownPeers: [knownKey])
        let relay = LANRelay(transport: restrictedTransport)
        // Verify the relay is constructed (transport wired). Functional assertion is in LANRelayConformanceTests.
        let _ = relay

        // ── Row 4 + 5: SAS mismatch and tampered proposal ────────────────────
        // QRPairingCoordinator lives in MootGateway, so no check of it runs here.
        // Its functional tests are QRPairingCoordinatorTests (QR-2 and QR-3) in MootGatewayTests.

        // ── Rows 2 + 3: session-end determinism and ceiling ──────────────────
        // Functional tests: queuedEntryAfterChannelClose(close:) in LAN/LANRelayCloseChannelTests.swift
        // and authorizerWithholdsAboveCeilingFromLANInbox() in LAN/LANRelayOutboundCeilingTests.swift.
        // No smoke-check for these rows is added here.

        // If this function compiles and the assertions above pass, the conformance
        // surface for Rows 1 and 6 is confirmed at the kit layer.
    }
}
