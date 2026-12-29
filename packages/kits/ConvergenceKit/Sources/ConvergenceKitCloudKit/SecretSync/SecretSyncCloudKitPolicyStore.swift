import CloudKit
import ConvergenceKit
import Foundation

/// CloudKit-backed append-only policy store.
///
/// Immutable records may stage in either SecretSync zone but remain
/// non-authoritative. Only `compareAndAdvance` accepts the core module's
/// `SecretPolicyAdvancePrecondition`, and only its database-bound
/// `SecretSyncHeadCAS` can replace the per-scope mutable head.
///
/// The per-scope head is transport, not authority. Reading it and rebuilding
/// the graph it references establishes content-addressing and structure only,
/// so no member of this actor returns an entry in the `.committed` state. The
/// caller that holds credentials, a verifier and a freshness commitment is the
/// one entitled to decide that a graph is authoritative.
public actor SecretSyncCloudKitPolicyStore: SecretSyncPolicyStore {
    let database: any CloudKitDatabaseProtocol
    let digester: any SecretSyncDigesting
    let headCAS: SecretSyncHeadCAS

    public init(
        database: any CloudKitDatabaseProtocol,
        digester: any SecretSyncDigesting
    ) {
        self.database = database
        self.digester = digester
        self.headCAS = SecretSyncHeadCAS(database: database, digester: digester)
    }

    /// Deterministic construction seam for package tests. Production callers
    /// use the public two-argument initializer and cannot inject or backdate
    /// the recovery authority's time source.
    init(
        database: any CloudKitDatabaseProtocol,
        digester: any SecretSyncDigesting,
        recoveryTimeSource: @escaping @Sendable () -> UInt64
    ) {
        self.database = database
        self.digester = digester
        self.headCAS = SecretSyncHeadCAS(
            database: database,
            digester: digester,
            recoveryTimeSource: recoveryTimeSource
        )
    }
}
