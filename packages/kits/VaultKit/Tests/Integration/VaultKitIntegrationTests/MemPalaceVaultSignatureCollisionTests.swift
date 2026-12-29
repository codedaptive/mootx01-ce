import Testing
import Foundation
@testable import VaultKit

@Suite("MemPalace vault signature collisions")
struct MemPalaceVaultSignatureCollisionTests {
    @Test func collidingTunnelsAreBothCreatedOnVaultImport() async throws {
        let root = try PalaceImportTestSupport.collisionPalace(tunnels: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await PalaceBridgeTests().openEstate()
        let bridge = VaultBridge(kit: kit)
        let first = try await bridge.importMemPalace(at: root, into: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(first.tunnelsCreated == 2)
        let second = try await bridge.importMemPalace(at: root, into: handle, now: PalaceImportTestSupport.fixedNow)
        #expect(second.tunnelsCreated == 0)
    }
}
