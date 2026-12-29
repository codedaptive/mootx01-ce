// GeniusLocusKitErrorTests.swift
//
// The surface of `GeniusLocusKitError`. Its description text is pinned for
// every case by the shared vector
// `Tests/Conformance/genius_locus_kit_error_text_vectors.json`, which Rust's
// `Display` reads too. Its `Equatable` conformance (two values compare equal
// iff case and payload match) and its use as a thrown, caught error are
// pinned here.

import Testing
import Foundation
import CorpusKit
@testable import GeniusLocusKit

@Suite("GeniusLocusKitError surface")
struct GeniusLocusKitErrorTests {

    private let u1 = UUID(uuidString: "11111111-1111-1111-1111-111111111111")!
    private let u2 = UUID(uuidString: "22222222-2222-2222-2222-222222222222")!
    private let branch = UUID(uuidString: "33333333-3333-3333-3333-333333333333")!

    // MARK: - description

    private struct Fixture: Decodable {
        let schema: Int
        let rows: [Row]
    }
    private struct Row: Decodable {
        let `case`: String
        let ports: [String]
        let args: Args
        let text: String
    }
    private struct Args: Decodable {
        let key: String?, detail: String?, estateUUID: String?, reason: String?
        let low: Int?, high: Int?, source: String?, requester: String?
        let innerCase: String?, mode: String?, indexUnit: String?
        let drawerID: String?, signalID: String?, branchID: String?
        let expectedEstateUUID: String?, actualEstateUUID: String?, status: String?
        let active: Int?, maximum: Int?, lane: String?, factID: String?
    }

    private func makeError(_ row: Row) throws -> GeniusLocusKitError {
        let a = row.args
        func uuid(_ value: String?) throws -> UUID {
            let raw = try #require(value)
            return try #require(UUID(uuidString: raw))
        }
        switch row.case {
        case "invalidManifest": return .invalidManifest(key: try #require(a.key), detail: try #require(a.detail))
        case "estateNotOpen": return .estateNotOpen(estateUUID: try uuid(a.estateUUID))
        case "duplicateEstate": return .duplicateEstate(estateUUID: try uuid(a.estateUUID))
        case "invalidLatticeRegion": return .invalidLatticeRegion(low: try #require(a.low), high: try #require(a.high))
        case "estateQuiesced": return .estateQuiesced(estateUUID: try uuid(a.estateUUID))
        case "underlyingEstateFailure": return .underlyingEstateFailure(reason: try #require(a.reason))
        case "crossEstateReadRefused":
            let reason: FederatedReadRefusalReason
            switch a.reason {
            case "noActiveGrant": reason = .noActiveGrant
            case "grantExpired": reason = .grantExpired
            case "grantRevoked": reason = .grantRevoked
            case "budgetExhausted": reason = .budgetExhausted
            case "custodyRefused": reason = .custodyRefused
            case "invalidGrantSignature": reason = .invalidGrantSignature
            default: throw UnknownRow(name: "\(row.case) reason \(a.reason ?? "nil")")
            }
            return .crossEstateReadRefused(source: try uuid(a.source), requester: try uuid(a.requester), reason: reason)
        case "templateLibraryRefused":
            try #require(a.innerCase == "invalidLibrary")
            return .templateLibraryRefused(.invalidLibrary(try #require(a.detail)))
        case "corpusModeViolation":
            let mode: CorpusOperatingMode
            switch a.mode {
            case "standalone": mode = .standalone
            case "attached": mode = .attached
            default: throw UnknownRow(name: "\(row.case) mode \(a.mode ?? "nil")")
            }
            try #require(a.indexUnit == "wholeContent")
            return .corpusModeViolation(mode: mode, indexUnit: .wholeContent)
        case "counterExhausted": return .counterExhausted
        case "malformedDrawerID": return .malformedDrawerID(drawerID: try #require(a.drawerID))
        case "retrainBasisReasonRequired": return .retrainBasisReasonRequired
        case "sourceDrawerNotFound": return .sourceDrawerNotFound(drawerID: try #require(a.drawerID))
        case "schedulerSignalNotRegistered": return .schedulerSignalNotRegistered(SignalID(rawValue: try #require(a.signalID)))
        case "schedulerNotStarted": return .schedulerNotStarted(estateUUID: try uuid(a.estateUUID))
        case "branchNotTracked": return .branchNotTracked(branchID: try uuid(a.branchID))
        case "invalidPromotionTarget": return .invalidPromotionTarget(branchID: try uuid(a.branchID), expectedEstateUUID: try uuid(a.expectedEstateUUID), actualEstateUUID: try uuid(a.actualEstateUUID))
        case "branchNotActive":
            let raw = try #require(a.status)
            return .branchNotActive(branchID: try uuid(a.branchID), status: try #require(BranchStatus(rawValue: raw)))
        case "branchDisqualified": return .branchDisqualified(branchID: try uuid(a.branchID), reason: try #require(a.reason))
        case "emptyDisqualificationReason": return .emptyDisqualificationReason(branchID: try uuid(a.branchID))
        case "activeBranchQuotaExceeded": return .activeBranchQuotaExceeded(active: try #require(a.active), maximum: try #require(a.maximum))
        case "recallLaneUnavailable":
            let raw = try #require(a.lane)
            return .recallLaneUnavailable(try #require(RecallLane(rawValue: raw)))
        case "factNotProvisional": return .factNotProvisional(factID: try #require(a.factID))
        default: throw UnknownRow(name: row.case)
        }
    }
    private struct UnknownRow: Error { let name: String }

    @Test("every Swift error description matches its vector")
    func descriptions() throws {
        let path = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance")
            .appendingPathComponent("genius_locus_kit_error_text_vectors.json")
        let fixture = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: path))
        #expect(fixture.schema == 1)
        let rows = fixture.rows.filter { $0.ports.contains("swift") }
        let names = rows.map(\.case)
        let expected: Set<String> = ["invalidManifest", "estateNotOpen", "duplicateEstate", "invalidLatticeRegion", "estateQuiesced", "underlyingEstateFailure", "crossEstateReadRefused", "templateLibraryRefused", "corpusModeViolation", "counterExhausted", "malformedDrawerID", "sourceDrawerNotFound", "schedulerSignalNotRegistered", "schedulerNotStarted", "branchNotTracked", "invalidPromotionTarget", "branchNotActive", "branchDisqualified", "emptyDisqualificationReason", "activeBranchQuotaExceeded", "recallLaneUnavailable", "factNotProvisional", "retrainBasisReasonRequired"]
        #expect(Set(names) == expected)
        for row in rows {
            let error = try makeError(row)
            #expect(error.description == row.text, "row \(row.case) \(row.args.mode ?? row.args.reason ?? "")")
        }
    }

    // MARK: - Equatable

    @Test
    func equalWhenCaseAndPayloadMatch() {
        #expect(GeniusLocusKitError.estateNotOpen(estateUUID: u1)
                == GeniusLocusKitError.estateNotOpen(estateUUID: u1))
        #expect(GeniusLocusKitError.invalidLatticeRegion(low: 10, high: 4)
                == GeniusLocusKitError.invalidLatticeRegion(low: 10, high: 4))
        #expect(GeniusLocusKitError.crossEstateReadRefused(source: u1, requester: u2, reason: .grantExpired)
                == GeniusLocusKitError.crossEstateReadRefused(source: u1, requester: u2, reason: .grantExpired))
    }

    @Test
    func notEqualWhenPayloadDiffers() {
        #expect(GeniusLocusKitError.estateNotOpen(estateUUID: u1)
                != GeniusLocusKitError.estateNotOpen(estateUUID: u2))
        #expect(GeniusLocusKitError.invalidLatticeRegion(low: 10, high: 4)
                != GeniusLocusKitError.invalidLatticeRegion(low: 4, high: 10))
        #expect(GeniusLocusKitError.crossEstateReadRefused(source: u1, requester: u2, reason: .noActiveGrant)
                != GeniusLocusKitError.crossEstateReadRefused(source: u1, requester: u2, reason: .grantExpired))
    }

    @Test
    func notEqualWhenCaseDiffers() {
        #expect(GeniusLocusKitError.estateNotOpen(estateUUID: u1)
                != GeniusLocusKitError.duplicateEstate(estateUUID: u1))
        #expect(GeniusLocusKitError.branchNotTracked(branchID: branch)
                != GeniusLocusKitError.schedulerNotStarted(estateUUID: branch))
    }

    // MARK: - usable as Error

    @Test
    func isThrowableAndCatchableAsTypedError() {
        func boom() throws { throw GeniusLocusKitError.duplicateEstate(estateUUID: u1) }
        #expect(throws: GeniusLocusKitError.duplicateEstate(estateUUID: u1)) {
            try boom()
        }
    }
}
