// Peer suite for CorpusKitError (Sources/CorpusKit/CorpusKitError.swift).
// The error enum is Equatable and Sendable. Most cases carry a diagnostic
// String; drainTimeout(pending:inFlight:) carries two Int counts, and
// retrainingSkipped carries a RetrainingSkipReason. These assertions pin
// the Equatable contract and the description text (CorpusKitError+Description.swift)
// from the shared table, which CorpusKitErrorTextVectors.swift loads.

import Foundation
import Testing
@testable import CorpusKit

@Suite("CorpusKitError")
struct CorpusKitErrorTests {

    @Test func descriptionMatchesSharedVectors() throws {
        for row in try loadErrorTextVectors() {
            let message = row.message ?? ""
            let error: CorpusKitError
            switch row.caseName {
            case "encodingFailure": error = .encodingFailure(message)
            case "decodingFailure": error = .decodingFailure(message)
            case "tokenizerUnavailable": error = .tokenizerUnavailable(message)
            case "modelUnavailable": error = .modelUnavailable(message)
            case "embeddingFailed": error = .embeddingFailed(message)
            case "storeUnavailable": error = .storeUnavailable(message)
            case "drainTimeout":
                error = .drainTimeout(pending: try #require(row.pending), inFlight: try #require(row.inFlight))
            case "notTrainable": error = .notTrainable(message)
            case "attachedModeViolation": error = .attachedModeViolation(message)
            case "invalidConfiguration": error = .invalidConfiguration(message)
            case "staleRevision": error = .staleRevision(message)
            case "counterExhausted": error = .counterExhausted
            case "ingestAccountingMaintenanceRequired": error = .ingestAccountingMaintenanceRequired
            case "retrainingSkipped":
                let reason: RetrainingSkipReason
                switch try #require(row.reason) {
                case "documentLimit": reason = .documentLimit(actual: try #require(row.actual), limit: try #require(row.limit))
                case "cancelled": reason = .cancelled
                case "deadlineExceeded": reason = .deadlineExceeded
                default: throw VectorError.unknownReason
                }
                error = .retrainingSkipped(reason)
            default: throw VectorError.unknownCase
            }
            let label = "\(row.caseName) \(row.reason ?? row.message ?? "")"
            #expect(String(describing: error) == row.text, "\(label)")
            #expect(Array(String(describing: error).utf8) == Array(row.text.utf8), "\(label)")
        }
    }

    @Test func migrationRequiredNamesBothVersionsAndTheUpgrade() {
        #expect(CorpusKitError.migrationRequired(stored: 3, required: 5).description
            == "CorpusKit store is at schema version 3, below the required 5; run mootx01 upgrade")
    }

    @Test func sharedVectorCoverage() throws {
        let rows = try loadErrorTextVectors()
        #expect(Set(rows.map(\.caseName)) == Set([
            "encodingFailure", "decodingFailure", "tokenizerUnavailable", "modelUnavailable",
            "embeddingFailed", "storeUnavailable", "drainTimeout", "notTrainable",
            "attachedModeViolation", "invalidConfiguration", "staleRevision", "counterExhausted",
            "ingestAccountingMaintenanceRequired", "retrainingSkipped"
        ]))
        #expect(Set(rows.compactMap(\.reason)) == Set(["documentLimit", "cancelled", "deadlineExceeded"]))
    }

    @Test func equalWhenSameCaseAndPayload() {
        #expect(CorpusKitError.encodingFailure("x") == .encodingFailure("x"))
        #expect(CorpusKitError.storeUnavailable("db") == .storeUnavailable("db"))
    }

    @Test func notEqualWhenPayloadDiffers() {
        #expect(CorpusKitError.decodingFailure("a") != .decodingFailure("b"))
    }

    @Test func notEqualWhenCaseDiffers() {
        #expect(CorpusKitError.tokenizerUnavailable("t") != .modelUnavailable("t"))
        #expect(CorpusKitError.embeddingFailed("e") != .storeUnavailable("e"))
    }

    // The attached-accounting maintenance guard carries no payload. It equals
    // itself, differs from every other case, and is not a permanent refusal.
    @Test func ingestAccountingMaintenanceRequiredEqualsItself() {
        #expect(CorpusKitError.ingestAccountingMaintenanceRequired == .ingestAccountingMaintenanceRequired)
    }

    @Test func ingestAccountingMaintenanceRequiredDiffersFromOtherCases() {
        #expect(CorpusKitError.ingestAccountingMaintenanceRequired != .counterExhausted)
        #expect(CorpusKitError.ingestAccountingMaintenanceRequired != .storeUnavailable("ingest accounting"))
    }
}
