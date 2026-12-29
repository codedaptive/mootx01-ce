// CorpusContentChange.swift
//
// One entry of the content change feed.

/// One entry of the content change feed. Carries identity, revision, and
/// digest ONLY — never text.
public enum CorpusContentChange: Sendable, Equatable {
    case upsert(id: CorpusContentID, revision: Int64, digest: String)
    case remove(id: CorpusContentID, revision: Int64)

    public var id: CorpusContentID {
        switch self {
        case .upsert(let id, _, _), .remove(let id, _): return id
        }
    }

    public var revision: Int64 {
        switch self {
        case .upsert(_, let revision, _), .remove(_, let revision): return revision
        }
    }
}
