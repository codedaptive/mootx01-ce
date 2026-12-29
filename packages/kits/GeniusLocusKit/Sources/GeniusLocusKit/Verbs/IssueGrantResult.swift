import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

// MARK: - Grant surface

/// The result of issuing a grant.
///
/// `scopeKey` is non-nil only for custody mode 2 (handed-over): the
/// derived scope key is returned to the caller exactly once at issue.
/// For mode 1 (mediated) it is nil — the key stays in the vault.
public struct IssueGrantResult: Sendable {
    public let grant: Grant
    public let scopeKey: Data?
}
