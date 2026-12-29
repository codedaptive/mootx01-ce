// DrawerStore+appendAuditEvent.swift
//
// `appendAuditEvent`: Append an arbitrary audit event to this estate's audit log.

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
    /// Append an arbitrary audit event to this estate's audit log.
    ///
    /// Exposes the same `storage.auditLog.append` path as
    /// `sealExpungeAudit` under a semantically distinct name so callers
    /// that are recording supplementary events (e.g. the dataset table-drop
    /// audit appended by GLK's `GeniusLocusKit.expunge` cascade) can express
    /// their intent at the call site rather than borrowing the expunge-sealing
    /// name. The storage operation is identical in both cases.
    ///
    /// Used by `Estate.appendAuditEvent(_:)`, which exposes this through the
    /// Estate actor boundary to GeniusLocusKit (MX-TAB-4).
    ///
    /// Deterministic: the caller threads the same `now` the verb received;
    /// never calls Date() here.
    public func appendAuditEvent(_ event: AuditEvent) async throws {
        try await storage.auditLog.append(event)
    }
}
