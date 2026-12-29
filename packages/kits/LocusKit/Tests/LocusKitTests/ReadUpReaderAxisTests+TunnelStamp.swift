// ReadUpReaderAxisTests+TunnelStamp.swift
//
// Vectors 4 and 5 of ReadUpReaderAxisTests: the tunnel stamp, on the endpoint tier and on the
// caller's own tier.

import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension ReadUpReaderAxisTests {

    // MARK: - Vector 4: tunnel stamp, endpoint tier read up

    /// A tunnel whose own tier is normal, with one endpoint at raw 0...63 and
    /// the other at raw 0. The stamped tier is the tier of the raw read up, from
    /// either endpoint position. Raws 33-63 stamp secret.
    @Test("stamp endpoint: a tunnel takes the tier read up from either endpoint drawer at raw 0...63")
    func stampEndpointTierIsReadUp() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: now)
        let zero = drawer("endpoint at raw 0")
        try await store.addDrawer(zero, now: now)
        var mismatches: [String] = []
        for raw in Int64(0)...63 {
            let endpoint = drawer("endpoint at raw \(raw)")
            try await store.addDrawer(endpoint, now: now)
            try await overwrite(storage, table: "drawers", id: endpoint.id, ["adjectiveBitmap": .bitmap(raw << 6)])
            let expectedTier = Int64(contractTier(raw).rawValue)

            let asSource = try await DrawerStore.stampedTunnel(
                tunnel("stamp-source-\(raw)", source: endpoint.id, target: zero.id), rows: storage.rowStore)
            if (asSource.adjectiveBitmap >> 6) & 63 != expectedTier {
                mismatches.append("raw \(raw) as source: stamped tier \((asSource.adjectiveBitmap >> 6) & 63), expected \(expectedTier)")
            }
            let asTarget = try await DrawerStore.stampedTunnel(
                tunnel("stamp-target-\(raw)", source: zero.id, target: endpoint.id), rows: storage.rowStore)
            if (asTarget.adjectiveBitmap >> 6) & 63 != expectedTier {
                mismatches.append("raw \(raw) as target: stamped tier \((asTarget.adjectiveBitmap >> 6) & 63), expected \(expectedTier)")
            }
        }
        #expect(mismatches.isEmpty,
                "stamp endpoint: \(mismatches.count) endpoint raws stamp the wrong tier: \(mismatches.joined(separator: "; "))")
    }

    // MARK: - Vector 5: tunnel stamp, caller's own tier

    /// A tunnel whose own sensitivity raw is 0...63 is refused by the stamp
    /// (`invalidContent`) unless the raw is a declared tier. A declared raw is
    /// admitted and stamped at that tier.
    @Test("stamp caller tier: a tunnel's own sensitivity raw 0...63 is refused unless it is a declared tier")
    func stampRefusesUndeclaredCallerTier() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        var mismatches: [String] = []
        for raw in Int64(0)...63 {
            let caller = tunnel("caller-\(raw)", adjective: raw << 6)
            if declaredSensitivity.contains(raw) {
                do {
                    let stamped = try await DrawerStore.stampedTunnel(caller, rows: storage.rowStore)
                    if (stamped.adjectiveBitmap >> 6) & 63 != raw {
                        mismatches.append("declared raw \(raw): stamped tier \((stamped.adjectiveBitmap >> 6) & 63)")
                    }
                } catch {
                    mismatches.append("declared raw \(raw): refused with \(error)")
                }
            } else {
                do {
                    _ = try await DrawerStore.stampedTunnel(caller, rows: storage.rowStore)
                    mismatches.append("undeclared raw \(raw): admitted")
                } catch LocusKitError.invalidContent(_) {
                    // Refused as an undeclared sensitivity field, as required.
                } catch {
                    mismatches.append("undeclared raw \(raw): threw \(error), expected invalidContent")
                }
            }
        }
        #expect(mismatches.isEmpty,
                "caller stamp: \(mismatches.count) raws decode wrong: \(mismatches.joined(separator: "; "))")
    }
}
