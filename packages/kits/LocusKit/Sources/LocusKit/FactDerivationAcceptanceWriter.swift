import Foundation
import CryptoKit
import PersistenceKit

public typealias FactDerivationAcceptanceWriter = @Sendable (
    any RowStore, FactDerivationSourceGuard
) async throws -> FactDerivationPublicationDecision
