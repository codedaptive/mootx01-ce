// CorpusProviderCountsStore+Decode.swift
// Decodes counts and reference rows from either backend's value forms.

import Foundation
import PersistenceKit

extension CorpusProviderCountsStore {

    private struct ReferenceExtension: Codable {
        let kind: String
        let terms: [String]?
    }

    // MARK: - Decode

    /// Decode a counts row, tolerant of BOTH the semantic TypedValue forms the
    /// InMemory backend preserves AND the primitive forms the SQLite backend
    /// returns on read (a TIMESTAMP column is physically TEXT ISO8601). A
    /// semantic-only reader would silently drop every row on reopen and the
    /// maintained counts would be lost on restart. A row failing any field match
    /// yields nil rather than fabricated counts.
    static func decode(_ row: StorageRow) -> PersistedCounts? {
        guard case let .text(modelID) = row["model_id"] ?? .null,
              case let .text(modelVersion) = row["model_version"] ?? .null,
              case let .blob(counts) = row["counts"] ?? .null,
              case let .int(docCount) = row["doc_count"] ?? .null,
              case let .int(vocabSize) = row["vocab_size"] ?? .null,
              let updatedAt = decodeDate(row["updated_at"]) else {
            return nil
        }
        return PersistedCounts(
            modelID: modelID,
            modelVersion: modelVersion,
            counts: counts,
            documentCount: Int(docCount),
            vocabSize: Int(vocabSize),
            updatedAt: updatedAt
        )
    }

    static func decodeReference(_ row: StorageRow) -> PersistedCountsReference? {
        guard case let .text(modelID) = row["model_id"] ?? .null,
              case let .text(modelVersion) = row["model_version"] ?? .null,
              case let .text(contentID) = row["content_id"] ?? .null,
              case let .int(revision) = row["revision"] ?? .null,
              case let .text(digest) = row["digest"] ?? .null,
              let updatedAt = decodeDate(row["updated_at"])
        else { return nil }
        let decodedExtension: (isSubsumed: Bool, terms: [String]) = {
            let data: Data?
            switch row["ext"] ?? .null {
            case let .json(value), let .blob(value):
                data = value
            default:
                data = nil
            }
            guard let data else { return (false, []) }
            if data == Self.subsumedReferenceExt { return (true, []) }
            guard let ext = try? JSONDecoder().decode(ReferenceExtension.self, from: data),
                  ext.kind == "growth"
            else { return (false, []) }
            let terms = Array(Set(ext.terms ?? [])).filter { term in
                term.utf8.count == 64 && term.utf8.allSatisfy {
                    ($0 >= 48 && $0 <= 57) || ($0 >= 97 && $0 <= 102)
                }
            }.sorted()
            return (false, terms)
        }()
        return PersistedCountsReference(
            modelID: modelID, modelVersion: modelVersion, contentID: contentID,
            revision: revision, digest: digest, updatedAt: updatedAt,
            flags: decodedExtension.isSubsumed ? PersistedCountsReference.flagSubsumed : 0,
            growthTermDigests: decodedExtension.terms)
    }

    /// Decode `updated_at` tolerant of `.timestamp` (InMemory) and `.text`
    /// ISO8601 (SQLite, where a TIMESTAMP column is physically TEXT). The SQLite
    /// backend writes the fractional-second form, so that parser is tried first,
    /// then the whole-second form. Formatters are local (Swift 6 strict
    /// concurrency disallows shared non-Sendable globals); not a hot path.
    private static func decodeDate(_ value: TypedValue?) -> Date? {
        switch value ?? .null {
        case let .timestamp(d):
            return d
        case let .text(s):
            let fractional = ISO8601DateFormatter()
            fractional.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
            if let d = fractional.date(from: s) { return d }
            let whole = ISO8601DateFormatter()
            whole.formatOptions = [.withInternetDateTime]
            return whole.date(from: s)
        default:
            return nil
        }
    }
}
