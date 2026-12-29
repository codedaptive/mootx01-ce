// GeniusLocusKit+auditLog.swift
//
// Reading an estate's unified audit log.
// Part of the GeniusLocusKit actor; its stored state is in GeniusLocusKit.swift.

import ConvergenceKit
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import LatticeLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateML
import SubstrateTypes
import SynapseKit

public extension GeniusLocusKit {

    /// Return a snapshot of the unified audit log for the given handle.
    ///
    /// Paginates `_storagekit_audit` with an HLC cursor. Audit data lives on
    /// disk; this method reads it directly.
    ///
    /// The returned `UnifiedAuditLog` is a value type, safe to use
    /// outside the actor without aliasing any shared state.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is
    ///   not in the registry (stale or never issued); any storage-tier
    ///   error surfaced by `AuditLog.iterate`.
    func auditLog(for handle: EstateHandle) async throws -> UnifiedAuditLog {
        let storage = try openStorage(handle)
        // Paginate with an HLC cursor. `iterate` returns HLC-ascending and
        // enforces the page limit, so a single fixed LIMIT would silently drop
        // audit rows past the first page, grant and sensitivity records included.
        // Loop until a short page signals the end, advancing the cursor past the
        // last HLC. AuditBridge converts each substrate AuditEvent to one or more
        // UnifiedAuditEntries.
        let pageSize = 10_000
        var log = UnifiedAuditLog()
        var after: HLC? = nil
        while true {
            let page = try await storage.auditLog.iterate(
                after: after, rowID: nil, limit: pageSize)
            if page.isEmpty { break }
            log.add(contentsOf: page.flatMap { AuditBridge.bridge($0) })
            if page.count < pageSize { break }
            after = page.last?.hlc
        }
        return log
    }
}
