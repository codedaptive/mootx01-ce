// DrawerStore+sealExpungeAudit.swift
//
// `sealExpungeAudit`: Seal a previously prepared expunge audit event.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Seal a previously prepared expunge audit event.
    ///
    /// Called by GLK's `GeniusLocusKit.expunge` after the cross-kit vector
    /// delete step succeeds, when `expungeGated(sealAudit:false)` is
    /// used to split the storage mutation from the audit seal.
    ///
    /// Appends `event` directly to the audit log outside any transaction
    /// — the storage half of the expunge already committed. The event
    /// carries verb `"tombstone"` and the gate-computed afterBitmaps from
    /// the original mutation, so rebuild via `feedAuditLog` produces the
    /// same unified log entry as the fully-atomic (sealAudit:true) path.
    ///
    /// Deterministic: the caller threads the same `now` the verb received;
    /// never calls Date() here.
    public func sealExpungeAudit(_ event: AuditEvent) async throws {
        try await storage.auditLog.append(event)
    }
}
