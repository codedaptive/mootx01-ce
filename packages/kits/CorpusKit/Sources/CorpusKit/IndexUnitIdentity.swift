// IndexUnitIdentity.swift
// Maps a derived-row key back to its canonical content identity.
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

// MARK: - Index-unit identity

/// Maps a derived-row key back to its canonical content identity. In the
/// GLK/MOOTx01 build this compiles to the identity function because passage
/// keys cannot be produced. The parsing branch exists only in standalone
/// passage builds.
package enum IndexUnitIdentity {
    /// Reserved internal separator. Content IDs reject it in every build, so a passage
    /// key (which carries it after the content ID) can never equal a content ID.
    package static let reservedSeparator = "\u{1F}"

    package static func contentID(fromItemKey key: String) -> CorpusContentID {
#if CORPUSKIT_STANDALONE_PASSAGES
        guard let range = key.range(of: reservedSeparator) else { return key }
        return String(key[key.startIndex..<range.lowerBound])
#else
        return key
#endif
    }

    static func evidence(fromItemKey key: String) -> CorpusEvidence? {
#if CORPUSKIT_STANDALONE_PASSAGES
        let parts = key.components(separatedBy: reservedSeparator)
        guard parts.count == 4, let start = Int(parts[2]), let length = Int(parts[3]) else {
            return nil
        }
        return CorpusEvidence(passageID: key, utf8Start: start, utf8Length: length)
#else
        return nil
#endif
    }
}
