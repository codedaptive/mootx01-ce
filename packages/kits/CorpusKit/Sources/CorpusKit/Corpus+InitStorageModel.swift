import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

extension Corpus {
    /// Construct a single-provider Corpus against a PersistenceKit Storage.
    public init(
        storage: any Storage,
        model: EmbeddingModel = .default,
        claimGate: (any QueueClaimGate)? = nil
    ) async throws {
        try await self.init(storage: storage, models: [model], claimGate: claimGate)
    }
}
