import Foundation
import PersistenceKit
import SubstrateTypes

extension CorpusIngestAccountingSchema {
    /// Reject any exact-token mismatch without rebasing to the current authority.
    static func validateSnapshot(expected: CorpusAccountingSnapshot, current: CorpusAccountingSnapshot) throws {
        guard expected == current else { throw CorpusKitError.ingestAccountingMaintenanceRequired }
    }

    /// Pure arithmetic only: no allocation, reservation or checkpoint write.
    static func checkedSuccessor(_ value: Int64) throws -> Int64 {
        _ = try nonnegative(value)
        guard value < Int64.max else { throw CorpusKitError.ingestAccountingMaintenanceRequired }
        return value + 1
    }

    static func validateWorkRow(_ row: StorageRow) throws {
        try canonicalChunkID(row)
        guard try !text(row, "source_id").isEmpty else {
            throw CorpusKitError.decodingFailure("Empty work source identity")
        }
        let stamp = try blob(row, "stamp")
        guard stamp.count == 16 else { throw CorpusKitError.decodingFailure("Invalid HLC wire length") }
        _ = try HLC(wireBytes: Array(stamp))
        _ = try timestamp(row, "original_write_instant")
        _ = try positive(integer(row, "admission_epoch"))
        let admission = try positive(integer(row, "admission_sequence"))
        _ = try bitmap(row, "requirements_bitmap")
        try validateSequence(
            integer(row, "keyword_admission_sequence"),
            present: nonnegative(integer(row, "keyword_epoch")) > 0, admission: admission)
        let lifecycle = try bitmap(row, "lifecycle_bitmap")
        guard lifecycle == 1 || lifecycle == 2 else {
            throw CorpusKitError.decodingFailure("Work lifecycle must have exactly one state bit")
        }
    }

    static func validateModelWorkRow(_ row: StorageRow) throws {
        try canonicalChunkID(row)
        guard try !text(row, "model_id").isEmpty, try !text(row, "model_version").isEmpty else {
            throw CorpusKitError.decodingFailure("Empty model identity")
        }
        _ = try positive(integer(row, "accounting_epoch"))
        let admission = try positive(integer(row, "admission_sequence"))
        let requirements = try bitmap(row, "requirements_bitmap")
        let representation = try bitmap(row, "representation_bitmap")
        let derived = try bitmap(row, "derived_bitmap")
        guard representation != 0, derived & ~representation == 0 else {
            throw CorpusKitError.decodingFailure("Invalid representation or derived bits")
        }
        try validateSequence(
            integer(row, "derived_admission_sequence"), present: derived != 0, admission: admission)
        let payment = try bitmap(row, "payment_bitmap")
        guard payment & ~requirements == 0 else {
            throw CorpusKitError.decodingFailure("Payment bits exceed requirements")
        }
        try validateSequence(
            integer(row, "paid_admission_sequence"), present: payment & countsBit != 0, admission: admission)
        guard try (nonnegative(integer(row, "payment_revision")) == 0) == (payment & countsBit == 0) else {
            throw CorpusKitError.decodingFailure("Invalid counts payment revision")
        }
        switch (try nonnegative(integer(row, "basis_generation")), row["basis_digest"]) {
        case (0, .some(.null)): break
        case (1..., .some(.text(let digest))) where !digest.isEmpty: break
        default: throw CorpusKitError.decodingFailure("Basis generation and digest disagree")
        }
        switch row["codec_identity"] {
        case .some(.null) where requirements & countsBit == 0: break
        case .some(.blob(let codec)) where requirements & countsBit == 0 || !codec.isEmpty: break
        default: throw CorpusKitError.decodingFailure("Invalid or absent counts codec identity")
        }
    }

    private static func validateSequence(_ value: Int64, present: Bool, admission: Int64) throws {
        guard try nonnegative(value) <= admission, (value > 0) == present else {
            throw CorpusKitError.decodingFailure("Invalid accounting evidence sequence")
        }
    }
}
