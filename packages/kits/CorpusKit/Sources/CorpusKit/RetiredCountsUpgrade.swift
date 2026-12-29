// RetiredCountsUpgrade.swift
// The retired-counts ownership scan; the frame predicate is in RetiredCountsUpgrade+Frame.swift.

import Foundation
import PersistenceKit

// This predicate is confined to the explicit upgrade entries in
// CorpusProviderCountsStore+RetiredLegacyCounts.swift. It freezes
// the codec-1 writers as the stable v1.0.40 release has them, at
// 06574f2c377ef384cf814bb99286abd70dc860cd (annotated tag object
// fed073c29c57c9a690a6ef859200dd9f1e20464f): the RandomIndexingProvider and
// LsaProvider serializeCounts bodies and the BasisCodec primitives they call.
// That stable source is the validation authority for the grammar. The supplementary
// generator-transcription history (the commit that introduced the counts writer and
// the proof commit; their ids are the provenance.proof block of
// retired_counts_upgrade_vectors.json) is not the stable receipt.
// It does not import a provider or use a runtime decoder to infer ownership.
internal enum RetiredCountsUpgrade {
    static let counts = "corpus_provider_counts"
    static let references = "corpus_provider_count_references"
    static let basis = "corpus_provider_basis"
    static let ri = "random-indexing-v1"
    static let lsa = "lsa-v1"

    private enum Invariant: Error {
        case invalidKey
        case invalidBlob
        case unreadableProjectedRows(Int)
        case affectedRows(Int)
        case rowRemains(Int)
    }

    static func failure(phase: String, key: String, error: any Error) -> CorpusKitError {
        .storeUnavailable("retired counts upgrade \(phase) [\(key)]: \(error)")
    }

    static func predicate(table: String, model: String, version: String) -> StoragePredicate {
        .and([
            .eq(Column(table: table, name: "model_id"), .text(model)),
            .eq(Column(table: table, name: "model_version"), .text(version))
        ])
    }

    static func scan(_ rows: any RowStore, deleting: Bool) async throws -> CorpusCountsUpgradeReport {
        var phase = "read counts"
        var key = "all generations"
        do {
            // The read is projected to the three ownership columns, which every
            // backend and the cache decorator decode and return alone, so an
            // undecodable cell in another column does not reach this scan.
            // Reject every skipped row: ownership needs a complete raw scan,
            // never a best-effort report or a deletion from a partial scan.
            let projected = try await rows.querySkipCorrupt(
                table: counts, where: nil, orderBy: [], limit: nil, offset: nil,
                columns: ["model_id", "model_version", "counts"])
            guard projected.skipped == 0 else {
                throw Invariant.unreadableProjectedRows(projected.skipped)
            }
            let raw = projected.rows
            // All three tables are required even when no counts rows exist.
            for table in [references, basis] {
                phase = "read schema \(table)"
                _ = try await rows.count(table: table, where: nil)
            }
            var observations: [CorpusCountsUpgradeObservation] = []
            for row in raw {
                phase = "read counts key"
                key = "all generations"
                guard case let .text(model) = row["model_id"] ?? .null,
                      case let .text(version) = row["model_version"] ?? .null else {
                    throw Invariant.invalidKey
                }
                key = "\(model)@\(version)"
                guard case let .blob(bytes) = row["counts"] ?? .null else {
                    throw Invariant.invalidBlob
                }
                // COUNT(*) sees every exact-generation row, including references
                // whose revision, digest, timestamp or ext a typed decoder rejects.
                phase = "read references"
                let referenceCount = try await rows.count(
                    table: references, where: predicate(table: references, model: model, version: version))
                phase = "read basis"
                let basisCount = try await rows.count(
                    table: basis, where: predicate(table: basis, model: model, version: version))
                var (classification, reason) = classify(model: model, version: version, bytes: bytes)
                var action = CorpusCountsUpgradeAction.unchanged
                if classification == .ownedRetiredRI || classification == .ownedRetiredLSA {
                    if referenceCount != 0 {
                        classification = .mixed
                        reason = .referencesPresent
                    } else if deleting {
                        let exactKey = predicate(table: counts, model: model, version: version)
                        phase = "delete"
                        let affected = try await rows.delete(table: counts, where: exactKey)
                        phase = "affected"
                        guard affected == 1 else { throw Invariant.affectedRows(affected) }
                        phase = "verify"
                        let remaining = try await rows.count(table: counts, where: exactKey)
                        guard remaining == 0 else { throw Invariant.rowRemains(remaining) }
                        action = .deleted
                    } else {
                        action = .wouldDelete
                    }
                }
                observations.append(CorpusCountsUpgradeObservation(
                    modelID: model, modelVersion: version,
                    magicHex: bytes.prefix(4).map { String(format: "%02x", $0) }.joined(),
                    formatVersion: bytes.count >= 5 ? bytes[bytes.startIndex + 4] : nil,
                    classification: classification, reason: reason, action: action,
                    referenceCount: referenceCount, retiredBasisRowCount: basisCount))
            }
            observations.sort { left, right in
                let leftID = Array(left.modelID.utf8)
                let rightID = Array(right.modelID.utf8)
                return leftID == rightID
                    ? left.modelVersion.utf8.lexicographicallyPrecedes(right.modelVersion.utf8)
                    : leftID.lexicographicallyPrecedes(rightID)
            }
            return CorpusCountsUpgradeReport(observations: observations)
        } catch {
            throw failure(phase: phase, key: key, error: error)
        }
    }
}
