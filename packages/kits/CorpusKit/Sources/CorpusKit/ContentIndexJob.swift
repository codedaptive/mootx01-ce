// ContentIndexJob.swift
// The async index-work payload of the content engine (never text).
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

// MARK: - Queue payload

/// The async index-work payload: identity, revision, digest, cursor —
/// NEVER text. The worker resolves the current record by ID at work time.
/// Codable keys are the cross-port wire contract (Rust `ContentIndexJob`).
public struct ContentIndexJob: Sendable, Codable, Equatable {
    public enum Kind: String, Codable, Sendable {
        case upsert
        case remove
    }
    public let kind: Kind
    public let contentID: CorpusContentID
    public let revision: Int64
    /// Present for upserts; nil for removes.
    public let digest: String?
    /// The source cursor this change was drained at, when feed-driven.
    public let cursor: String?

    public init(
        kind: Kind, contentID: CorpusContentID, revision: Int64,
        digest: String?, cursor: String?
    ) {
        self.kind = kind
        self.contentID = contentID
        self.revision = revision
        self.digest = digest
        self.cursor = cursor
    }

    public init(change: CorpusContentChange, cursor: String?) {
        switch change {
        case .upsert(let id, let revision, let digest):
            self.init(kind: .upsert, contentID: id, revision: revision,
                      digest: digest, cursor: cursor)
        case .remove(let id, let revision):
            self.init(kind: .remove, contentID: id, revision: revision,
                      digest: nil, cursor: cursor)
        }
    }
}
