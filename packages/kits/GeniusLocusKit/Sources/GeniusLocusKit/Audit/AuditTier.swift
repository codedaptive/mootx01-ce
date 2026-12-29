// AuditTier.swift

import Foundation
import MootProductIdentity
import SubstrateKernel
import OSLog
import SubstrateTypes

// MARK: - Tier provenance

/// Storage tier an audit entry originated from. Persisted as a stable
/// raw string so wire-formats and on-disk encodings round-trip cleanly
/// across kit versions.
public enum AuditTier: String, Sendable, Codable, Hashable, CaseIterable {
    case locus
    case rag
}
