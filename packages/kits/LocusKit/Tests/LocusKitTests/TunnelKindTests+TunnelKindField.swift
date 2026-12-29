// TunnelKindTests+TunnelKindField.swift
// Tests for the Tunnel.kind field: its default, an explicit value, and its Codable round trip.

import Foundation
import Testing
@testable import LocusKit

extension TunnelKindTests {

    private func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    // MARK: - Tunnel.kind field

    @Test("Tunnel.kind defaults to .references when omitted")
    func tunnelKindDefaultsToReferences() {
        let now = t(1_700_000_000)
        let tunnel = Tunnel(
            id: "t-default",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "any",
            addedBy: "bilby", filedAt: now
        )
        #expect(tunnel.kind == .references)
    }

    @Test("Tunnel.kind round-trips when explicitly set")
    func tunnelKindExplicitlySet() {
        let now = t(1_700_000_000)
        let tunnel = Tunnel(
            id: "t-super",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "supersedes",
            kind: .supersedes,
            addedBy: "bilby", filedAt: now
        )
        #expect(tunnel.kind == .supersedes)
    }

    @Test("Tunnel.kind survives Codable round-trip")
    func tunnelKindCodableSurvives() throws {
        let now = t(1_700_000_000)
        let original = Tunnel(
            id: "t-codable",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "elaborates",
            kind: .elaborates,
            addedBy: "bilby", filedAt: now
        )
        let data = try JSONEncoder().encode(original)
        let decoded = try JSONDecoder().decode(Tunnel.self, from: data)
        #expect(decoded.kind == .elaborates)
        #expect(decoded == original)
    }

    @Test("All ten TunnelKind cases round-trip on Tunnel")
    func allKindsRoundTripOnTunnel() {
        let now = t(1_700_000_000)
        let allKinds: [TunnelKind] = [
            .supersedes, .references, .blocks, .validates, .contradicts,
            .derivesFrom, .covers, .elaborates, .respondsTo, .parent,
        ]
        for k in allKinds {
            let tunnel = Tunnel(
                id: "t-\(k.rawValue)",
                sourceWing: "w", sourceRoom: "r",
                targetWing: "w2", targetRoom: "r2",
                label: "x",
                kind: k,
                addedBy: "bilby", filedAt: now
            )
            #expect(tunnel.kind == k)
        }
    }
}
