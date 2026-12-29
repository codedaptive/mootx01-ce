// ReadUpReaderAxisTests+SensitivityRepair.swift
//
// Vectors 6 and 7 of ReadUpReaderAxisTests: the sensitivity repair, on the stored tier and on
// the caller's own tier.

import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension ReadUpReaderAxisTests {

    // MARK: - Vector 6: sensitivity repair, stored tier read up

    /// A tunnel stored at sensitivity raw 0...63, repaired with a normal caller
    /// bitmap, keeps the tier its stored raw reads up to. The repair never
    /// lowers it, and an off-tier raw is not read as normal.
    @Test("repair stored tier: a tunnel stored at raw 0...63 keeps its tier read up when repaired with a normal caller bitmap")
    func repairKeepsStoredTierReadUp() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: now)
        var mismatches: [String] = []
        for raw in Int64(0)...63 {
            let id = "repair-stored-\(raw)"
            _ = try await store.addTunnel(tunnel(id))
            try await overwrite(storage, table: "tunnels", id: id, ["adjectiveBitmap": .bitmap(raw << 6)])
            try await store.updateTunnelAdjBitmap(id: id, adjBitmap: 0)
            let repaired = try #require(try await store.getTunnel(id: id), "\(id): no tunnel")
            let tier = (repaired.adjectiveBitmap >> 6) & 63
            let expected = Int64(contractTier(raw).rawValue)
            if tier != expected {
                mismatches.append("stored raw \(raw): repaired tier \(tier), expected \(expected)")
            }
        }
        #expect(mismatches.isEmpty,
                "repair stored tier: \(mismatches.count) raws repaired to the wrong tier: \(mismatches.joined(separator: "; "))")
    }

    // MARK: - Vector 7: sensitivity repair, caller's own tier

    /// The repair refuses a caller bitmap whose sensitivity raw is undeclared,
    /// and a refused repair leaves the stored tunnel byte-identical. A declared
    /// raw is admitted and the stored tier becomes that raw (the floor is the
    /// stored tier, normal here).
    @Test("repair caller bitmap: a caller sensitivity raw 0...63 is refused unless declared, and a refused repair leaves the stored tunnel byte-identical")
    func repairRefusesUndeclaredCallerTier() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: now)
        var mismatches: [String] = []
        for raw in Int64(0)...63 {
            let id = "repair-caller-\(raw)"
            _ = try await store.addTunnel(tunnel(id))
            let before = try await row(storage, table: "tunnels", id: id)
            if declaredSensitivity.contains(raw) {
                do {
                    try await store.updateTunnelAdjBitmap(id: id, adjBitmap: raw << 6)
                } catch {
                    mismatches.append("declared raw \(raw): refused with \(error)")
                    continue
                }
                let stored = try #require(try await store.getTunnel(id: id), "\(id): no tunnel")
                if (stored.adjectiveBitmap >> 6) & 63 != raw {
                    mismatches.append("declared raw \(raw): stored tier \((stored.adjectiveBitmap >> 6) & 63)")
                }
            } else {
                do {
                    try await store.updateTunnelAdjBitmap(id: id, adjBitmap: raw << 6)
                    mismatches.append("undeclared raw \(raw): admitted")
                } catch LocusKitError.invalidContent(_) {
                    // Refused as an undeclared sensitivity field, as required.
                } catch {
                    mismatches.append("undeclared raw \(raw): threw \(error), expected invalidContent")
                }
                let after = try await row(storage, table: "tunnels", id: id)
                if after.values != before.values {
                    mismatches.append("undeclared raw \(raw): the refused repair changed the stored row")
                }
            }
        }
        #expect(mismatches.isEmpty,
                "repair caller bitmap: \(mismatches.count) raws decode wrong: \(mismatches.joined(separator: "; "))")
    }
}
