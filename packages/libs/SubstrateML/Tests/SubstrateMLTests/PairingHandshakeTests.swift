// PairingHandshakeTests.swift
//
// Pairing handshake per cookbook § 12.2 / paper § 9.2. Test suite for
// Sources/SubstrateML/PairingHandshake.swift. Estates are keyed by UUID, so
// the [0x11; 16] / [0x22; 16] estates map to the all-0x11 / all-0x22 UUIDs.
//
// Shared-family composition is checked against SubstrateTypes'
// HyperplaneFamily.blockFamilies, which owns block widths and per-block seeds.

import Foundation
import Testing
import SubstrateTypes
@testable import SubstrateML

@Suite("PairingHandshake shared family")
struct PairingHandshakeTests {

    private func nonce() -> PairingNonce {
        PairingNonce(bytes: (0..<32).map { UInt8($0) })
    }
    private func estateA() -> UUID { UUID(uuid: (0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
                                                 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11)) }
    private func estateB() -> UUID { UUID(uuid: (0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22,
                                                 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22)) }

    @Test func sharedFamilyKeyFormat() {
        #expect(PairingHandshake.sharedFamilyKey(case: .household, peerEstate: estateB()) == "H_shared_household_22222222")
        #expect(PairingHandshake.sharedFamilyKey(case: .fleet, peerEstate: estateB()) == "H_shared_fleet_22222222")
        #expect(PairingHandshake.sharedFamilyKey(case: .industry, peerEstate: estateB()) == "H_shared_industry_22222222")
    }

    @Test func sharedFamilyKeyIsLowercaseHex() {
        let peer = UUID(uuid: (0xAB, 0xCD, 0xEF, 0x01, 0, 0, 0, 0,
                               0, 0, 0, 0, 0, 0, 0, 0))
        #expect(PairingHandshake.sharedFamilyKey(case: .household, peerEstate: peer) == "H_shared_household_abcdef01")
    }

    @Test func seedWithPinnedValue() {
        // FNV-1a of bytes 0...31 followed by the lower estate's sixteen 0x11 bytes.
        #expect(nonce().seedWith(estateA: estateA(), estateB: estateB()) == 0xEC433359BA2626B5)
        #expect(nonce().seedWith(estateA: estateB(), estateB: estateA()) == 0xEC433359BA2626B5)
    }

    @Test func recordIsActive() {
        let time = HLC(physicalTime: 123, logicalCount: 4, nodeID: 5)
        var record = PairingRecord(peerEstate: estateB(), federationCase: .fleet,
                                   sharedFamilyKey: "H_shared_fleet_22222222", pairedAt: time, lastSyncAt: time)
        #expect(record.isActive)
        record.dissolvedAt = time
        #expect(!record.isActive)
    }

    private func zeroFamilies() -> [HyperplaneFamily] {
        let plane = Hyperplane(positiveMask: [0], negativeMask: [0], bitLength: 64)
        return (0..<4).map { HyperplaneFamily(blockIndex: $0, inputBitLength: 64,
                                               planes: Array(repeating: plane, count: 64)) }
    }

    @Test func buildPairEventFields() {
        let time = HLC(physicalTime: 123, logicalCount: 4, nodeID: 5)
        let event = PairingHandshake.buildPairEvent(peerEstate: estateB(), federationCase: .fleet, families: zeroFamilies(), hlc: time)
        #expect(event.mutationKind == "pair")
        #expect(event.peerEstate == estateB())
        #expect(event.federationCase == .fleet)
        // FNV-1a over the four zero-plane family hashes, in block order.
        #expect(event.sharedFamilyHash == 0x2CF25C7099E0AAEC)
        #expect(event.hlc == time)
    }

    @Test func buildUnpairEventFields() {
        let time = HLC(physicalTime: 123, logicalCount: 4, nodeID: 5)
        let event = PairingHandshake.buildUnpairEvent(peerEstate: estateB(), federationCase: .fleet, families: zeroFamilies(), hlc: time)
        #expect(event.mutationKind == "unpair")
        #expect(event.peerEstate == estateB())
        #expect(event.federationCase == .fleet)
        #expect(event.sharedFamilyHash == 0x2CF25C7099E0AAEC)
        #expect(event.hlc == time)
    }

    @Test func sharedFamilyIsBlockFamiliesOfExpandedSeed() {
        let base = HyperplaneFamily.expandSeed64(nonce().seedWith(estateA: estateA(), estateB: estateB()))
        // Compare sparse and full density to check density is forwarded.
        for density in [0.5, 1.0] {
            let shared = PairingHandshake.generateSharedFamily(
                nonce: nonce(), estateA: estateA(), estateB: estateB(), density: density)
            #expect(shared == HyperplaneFamily.blockFamilies(baseSeed: base, density: density))
        }
        let sparse = PairingHandshake.generateSharedFamily(
            nonce: nonce(), estateA: estateA(), estateB: estateB(), density: 0.5)
        let dense = PairingHandshake.generateSharedFamily(
            nonce: nonce(), estateA: estateA(), estateB: estateB(), density: 1.0)
        #expect(sparse != dense)
    }

    @Test("the shared family is independent of estate argument order")
    func sharedFamilyIsOrderIndependent() {
        let ab = PairingHandshake.generateSharedFamily(
            nonce: nonce(), estateA: estateA(), estateB: estateB(), density: 1.0)
        let ba = PairingHandshake.generateSharedFamily(
            nonce: nonce(), estateA: estateB(), estateB: estateA(), density: 1.0)
        #expect(ab.map { $0.canonicalHash() } == ba.map { $0.canonicalHash() })
    }
}
