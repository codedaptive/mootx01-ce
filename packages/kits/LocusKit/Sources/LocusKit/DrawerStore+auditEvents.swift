// DrawerStore+auditEvents.swift
//
// `auditEvents`: Estate-wide audit-log page in HLC order, starting strictly after `after` (nil =
// from the beginning), capped at `limit` events.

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
    /// Estate-wide audit-log page in HLC order, starting strictly after
    /// `after` (nil = from the beginning), capped at `limit` events. Thin
    /// pass-through to PersistenceKit's `AuditLog.iterate` — the C3/A6
    /// timing derivation pages the log through this seam with a persisted
    /// watermark instead of rescanning an append-only log from zero.
    public func auditEvents(after: HLC?, limit: Int) async throws -> [AuditEvent] {
        try await storage.auditLog.iterate(after: after, rowID: nil, limit: limit)
    }
}
