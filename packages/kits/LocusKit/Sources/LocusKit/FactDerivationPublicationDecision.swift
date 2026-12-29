import Foundation
import CryptoKit
import PersistenceKit

public enum FactDerivationPublicationDecision: Sendable {
    case publish
    case retainExisting
    case refuse
}
