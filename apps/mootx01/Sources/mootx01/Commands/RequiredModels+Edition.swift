// RequiredModels+Edition.swift
//
// The edition a binary was built as, and its models repository.

import CryptoKit
import Foundation
import MootInstallerCore
import MootProductIdentity

extension RequiredModels {
    /// The edition a binary was built as.
    enum Edition: Equatable, Sendable {
        case community, enterprise

        /// This build's edition, from the edition boundary: the Enterprise
        /// manifest (apps/mootx01/Package.swift, each edition's own copy) links
        /// the Enterprise-only `MootFoundationModelsKit` into this target
        /// (the edition boundary lists it as Enterprise-only); the Community
        /// manifest has no such module.
        static var current: Edition {
            #if canImport(MootFoundationModelsKit)
            return .enterprise
            #else
            return .community
            #endif
        }

        /// The repository this edition publishes its model releases on, the
        /// one its install scripts fetch from.
        var modelsRepository: String {
            switch self {
            case .community: return "codedaptive/mootx01-ce"
            case .enterprise: return "codedaptive/mootx01-ee"
            }
        }
    }
}
