// CaptureNowTests+Tunnel.swift

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

extension CaptureNowTests {
    // MARK: - Tunnel

    @Test("a standalone tunnel is stamped at the caller's now and writes no audit event")
    func capture_tunnel_uses_caller_now() async throws {
        let estate = try await sqliteEstate()
        let auditBefore = try await estate.store.storage.auditLog.count()
        let captured = try await estate.capture(TunnelCaptureFrame(
            sourceWing: "CaptureNow Tunnel", sourceRoom: "source-room",
            targetWing: "CaptureNow Tunnel", targetRoom: "target-room",
            label: "links", addedBy: "capture-now"), now: captureNowCaller)
        let stored = try #require(try await estate._peekTunnel(id: captured.id))
        #expect(stored.filedAt == captureNowCaller)
        #expect(try await estate.store.storage.auditLog.count() == auditBefore,
                "a tunnel capture writes no audit event")
    }
}
