// TunnelAuditTests+IdentitySpelling.swift: the identity spelling tests of TunnelAuditTests (UUID case, text boundary, ambiguity).
// One behaviour (how a tunnel id's spelling maps to one identity) in three tests, so the file stays whole past 150 lines.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

extension TunnelAuditTests {

    // MARK: - Identity spelling

    @Test("mixed_case_uuid_identity", arguments: ["InMemory", "SQLite"])
    func mixed_case_uuid_identity(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        // A UUID stored in mixed case is one identity in every case spelling.
        let mixed = "0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"
        try await h.store.addTunnel(tunnel(mixed))
        let rowBefore = try await rawRow(h.base, mixed)
        let auditBefore = try await auditCount(h.base)

        for spelling in [mixed.uppercased(), mixed.lowercased()] {
            let refusal = await thrownError {
                _ = try await h.store.addTunnelAudited(tunnel(spelling), changedBy: "mixed-actor", now: at(200))
            }
            #expect(isInvalidContent(refusal), "\(spelling) is the same identity as the stored \(mixed)")
        }
        #expect(try await h.store.allTunnels().count == 1, "no second row for another spelling")
        #expect(try await rawRow(h.base, mixed) == rowBefore, "the stored row is unchanged")
        #expect(try await auditCount(h.base) == auditBefore, "no event for a refused spelling")

        let retired = "1F2e3D4c-5b6A-4789-9abc-def012345678"
        try await h.store.addTunnel(tunnel(retired, operational: Tunnel.isRetiredBit))
        let out = try? await h.store.unretireTunnelAudited(
            id: retired.uppercased(), changedBy: "mixed-actor", now: at(300))
        #expect(out?.id == retired, "the canonical spelling returns the stored spelling")
        #expect(out?.isRetired == false)
        let events = try await auditEvents(h.base, retired)
        #expect(events.count == 1, "one mutate event for the one row")
        #expect(events.first?.rowId == RowKeyDerivation.deterministicRowKey(from: retired.uppercased()))

        // Text that is not UUID text keeps its case and stays distinct.
        _ = try await h.store.addTunnelAudited(tunnel("Alpha-Tunnel"), changedBy: "mixed-actor", now: at(400))
        _ = try await h.store.addTunnelAudited(tunnel("alpha-tunnel"), changedBy: "mixed-actor", now: at(400))
        #expect(try await h.store.getTunnel(id: "Alpha-Tunnel")?.id == "Alpha-Tunnel", "non-UUID text keeps its case")
        #expect(try await h.store.getTunnel(id: "alpha-tunnel")?.id == "alpha-tunnel",
                "a second non-UUID spelling is a distinct tunnel")

        // A parent's child is one drawer in every case spelling.
        let child = "2b3C4d5e-6f7A-4b8c-9d0e-1f2a3b4c5d6e"
        _ = try await h.store.addTunnelAudited(
            tunnel(TestStorage.tid("mixed-parent-first"), kind: .parent, sourceDrawerID: child),
            changedBy: "mixed-actor", now: at(500))
        let parentRefusal = await thrownError {
            _ = try await h.store.addTunnelAudited(
                tunnel(TestStorage.tid("mixed-parent-second"), kind: .parent, sourceDrawerID: child.uppercased()),
                changedBy: "mixed-actor", now: at(600))
        }
        #expect(isInvalidContent(parentRefusal), "a child spelled in another case already has a parent")
    }

    @Test("uuid_text_identity_boundary", arguments: ["InMemory", "SQLite"])
    func uuid_text_identity_boundary(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        // Identity is the full UTF-8 text. A UUID followed by NUL and a tail is not that UUID,
        // even though UUID(uuidString:) reads up to the NUL.
        let uuidA = "5e6F7a8b-9c0d-4e1f-8a2b-3c4d5e6f7a8b"
        let suffixA = uuidA + "\u{0}" + "tail"
        try await h.store.addTunnel(tunnel(suffixA, operational: Tunnel.isRetiredBit))
        let suffixBefore = try await rawRow(h.base, suffixA)
        let auditBefore = try await auditCount(h.base)

        let absent = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: uuidA, changedBy: "boundary-actor", now: at(100))
        }
        #expect((absent as? LocusKitError) == .tunnelNotFound(id: uuidA),
                "the bare UUID is absent: the suffixed row does not stand in for it")
        #expect(try await rawRow(h.base, suffixA) == suffixBefore, "the suffixed row is unchanged")
        #expect(try await auditCount(h.base) == auditBefore, "no event for the absent id")
        #expect(try await h.store.getTunnel(id: uuidA) == nil, "unretire files nothing for the bare UUID")

        _ = try await h.store.addTunnelAudited(tunnel(uuidA), changedBy: "boundary-actor", now: at(200))
        _ = try await h.store.addTunnelAudited(tunnel(uuidA + " "), changedBy: "boundary-actor", now: at(300))
        #expect(try await h.store.getTunnel(id: uuidA) != nil, "the bare UUID is a distinct identity and inserts")
        #expect(try await h.store.getTunnel(id: uuidA + " ") != nil, "a trailing space is a distinct identity")

        let bareBefore = try await rawRow(h.base, uuidA)
        let exact = try? await h.store.unretireTunnelAudited(id: suffixA, changedBy: "boundary-actor", now: at(400))
        #expect(exact?.id == suffixA, "the exact suffixed id unretires its own row")
        #expect(exact?.isRetired == false)
        #expect(try await rawRow(h.base, uuidA) == bareBefore, "the bare-UUID row is untouched")
        #expect(try await auditEvents(h.base, suffixA).count == 1, "one mutate event, on the suffixed row")
        #expect(try await auditEvents(h.base, uuidA).map(\.verb) == ["capture"],
                "the bare-UUID row keeps only its own genesis event")

        // A false candidate seeded first must not hide the genuine row behind it.
        let real = "2b3C4d5e-6f7A-4b8c-9d0e-1f2a3b4c5d6e"
        let falseCandidate = real.lowercased() + "\u{0}junk"
        try await h.store.addTunnel(tunnel(falseCandidate, operational: Tunnel.isRetiredBit))
        try await h.store.addTunnel(tunnel(real, operational: Tunnel.isRetiredBit))
        let falseBefore = try await rawRow(h.base, falseCandidate)
        let auditBeforeReal = try await auditCount(h.base)

        let genuine = try? await h.store.unretireTunnelAudited(
            id: real.uppercased(), changedBy: "boundary-actor", now: at(500))
        #expect(genuine?.id == real, "the genuine row is selected, in its stored spelling")
        #expect(try await rawRow(h.base, falseCandidate) == falseBefore, "the false candidate is unchanged")
        #expect(try await auditEvents(h.base, falseCandidate).isEmpty, "the false candidate has no event")
        #expect(try await auditCount(h.base) == auditBeforeReal + 1, "one event, for the genuine row only")

        let duplicate = await thrownError {
            _ = try await h.store.addTunnelAudited(tunnel(real.lowercased()), changedBy: "boundary-actor", now: at(600))
        }
        #expect(isInvalidContent(duplicate), "the genuine row refuses a duplicate spelling behind a false candidate")

        // Parent: a false child seeded first must not hide the genuine parent edge.
        let child = "7d8E9f0a-1b2C-4d3e-8f4a-5b6c7d8e9f0a"
        try await h.store.addTunnel(tunnel(TestStorage.tid("boundary-parent-false"), kind: .parent,
                                           sourceDrawerID: child + "\u{0}junk"))
        try await h.store.addTunnel(tunnel(TestStorage.tid("boundary-parent-real"), kind: .parent,
                                           sourceDrawerID: child))
        let parentRefusal = await thrownError {
            _ = try await h.store.addTunnelAudited(
                tunnel(TestStorage.tid("boundary-parent-second"), kind: .parent, sourceDrawerID: child.uppercased()),
                changedBy: "boundary-actor", now: at(700))
        }
        #expect(isInvalidContent(parentRefusal), "the genuine parent edge refuses a second parent in any case")

        // A clean child whose only neighbour is a suffixed child is a distinct child.
        let clean = "9a0B1c2d-3e4F-4a5b-8c6d-7e8f9a0b1c2d"
        try await h.store.addTunnel(tunnel(TestStorage.tid("boundary-clean-false"), kind: .parent,
                                           sourceDrawerID: clean + "\u{0}junk"))
        _ = try await h.store.addTunnelAudited(
            tunnel(TestStorage.tid("boundary-clean-parent"), kind: .parent, sourceDrawerID: clean),
            changedBy: "boundary-actor", now: at(800))
        #expect(try await h.store.getTunnel(id: TestStorage.tid("boundary-clean-parent")) != nil,
                "the suffixed neighbour does not refuse the clean child")
    }

    @Test("ambiguous_uuid_identity", arguments: ["InMemory", "SQLite"])
    func ambiguous_uuid_identity(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        // Two live rows with one UUID in two cases: no single genuine row exists. The contract is
        // an ambiguity refusal, never an unordered pick of the first row.
        let mixed = "8a9B0c1d-2e3F-4a5b-9c6d-7e8f9a0b1c2d"
        try await h.store.addTunnel(tunnel(mixed))
        try await h.store.addTunnel(tunnel(mixed.lowercased()))
        let mixedBefore = try await rawRow(h.base, mixed)
        let lowerBefore = try await rawRow(h.base, mixed.lowercased())
        let auditBefore = try await auditCount(h.base)

        let unretire = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: mixed.uppercased(), changedBy: "ambiguous-actor", now: at(100))
        }
        if let error = unretire as? LocusKitError, case .invalidContent(let message) = error {
            #expect(message == "Tunnel id \(mixed.uppercased()) matches 2 live rows")
        } else {
            Issue.record("expected invalidContent for ambiguous identity, got \(String(describing: unretire))")
        }
        #expect(try await rawRow(h.base, mixed) == mixedBefore, "the mixed-case row is unchanged")
        #expect(try await rawRow(h.base, mixed.lowercased()) == lowerBefore, "the lower-case row is unchanged")
        #expect(try await auditCount(h.base) == auditBefore, "the refused unretire writes no event")

        let duplicate = await thrownError {
            _ = try await h.store.addTunnelAudited(tunnel(mixed.uppercased()), changedBy: "ambiguous-actor", now: at(200))
        }
        #expect(isInvalidContent(duplicate), "a duplicate of an ambiguous identity is refused")
        #expect(try await h.store.allTunnels().count == 2, "the refused duplicate writes no third row")
        #expect(try await auditCount(h.base) == auditBefore, "the refused duplicate writes no event")

        // Parent: two live parent edges whose child is one UUID in two cases.
        let child = "3f4A5b6c-7d8E-4f9a-8b0c-1d2e3f4a5b6c"
        try await h.store.addTunnel(tunnel(TestStorage.tid("ambiguous-parent-a"), kind: .parent, sourceDrawerID: child))
        try await h.store.addTunnel(tunnel(TestStorage.tid("ambiguous-parent-b"), kind: .parent,
                                           sourceDrawerID: child.lowercased()))
        let parentRefusal = await thrownError {
            _ = try await h.store.addTunnelAudited(
                tunnel(TestStorage.tid("ambiguous-parent-c"), kind: .parent, sourceDrawerID: child.uppercased()),
                changedBy: "ambiguous-actor", now: at(300))
        }
        #expect(isInvalidContent(parentRefusal), "a child with genuine parent edges in any case refuses another")
        #expect(try await h.store.getTunnel(id: TestStorage.tid("ambiguous-parent-c")) == nil,
                "the refused parent writes no row")
    }
}
