// CorpusEvidence.swift
// Range evidence carried by a standalone passage hit.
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

// MARK: - Results

/// Range evidence for a standalone passage hit. Never changes result
/// identity — the hit's `id` is always the canonical content ID.
public struct CorpusEvidence: Sendable, Equatable {
    public let passageID: String
    public let utf8Start: Int
    public let utf8Length: Int

    public init(passageID: String, utf8Start: Int, utf8Length: Int) {
        self.passageID = passageID
        self.utf8Start = utf8Start
        self.utf8Length = utf8Length
    }
}
