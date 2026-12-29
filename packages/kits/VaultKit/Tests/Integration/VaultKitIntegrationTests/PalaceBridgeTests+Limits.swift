import Testing
import Foundation
import SQLite3
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import VaultKit

extension PalaceBridgeTests {
    // MARK: - Import bounds on the LIVE import path

    // PalaceBridge is the import path behind `moot_palace_import`, so the
    // bounds that protect the adapter must protect it too — capping only
    // the adapter would close the finding on paper. Same constants, same
    // error text, asserted here through the bridge entry point.

    @Test("bridge: an oversized tunnels.json is rejected before the file is read")
    func bridgeRejectsOversizedTunnelsBeforeRead() async throws {
        let (kit, handle) = try await openEstate()
        let root = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("palacebridge-bounds-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.copyItem(at: PalaceImportTestSupport.fixturePalaceURL, to: root)

        // Oversized AND malformed: a "malformed" diagnostic would prove the
        // file had been read and parsed before the size was checked.
        try String(repeating: "x", count: 4096).write(
            to: root.appendingPathComponent("tunnels.json"),
            atomically: true, encoding: .utf8)

        let bridge = PalaceBridge(
            kit: kit, limits: MemPalaceImportLimits(maxTunnelsJSONBytes: 1024))
        do {
            _ = try await bridge.importPalace(
                at: root, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))
            Issue.record("expected the tunnels.json limit to reject this palace")
        } catch {
            let message = "\(error)"
            #expect(message.contains("maxTunnelsJSONBytes"))
            #expect(message.contains("4096"), "the error must name the OBSERVED value")
            #expect(message.contains("1024"), "the error must name the LIMIT")
            #expect(!message.contains("malformed"))
        }
    }

    @Test("bridge: a row count over the cap is rejected, naming the limit")
    func bridgeRejectsRowCap() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = PalaceBridge(
            kit: kit, limits: MemPalaceImportLimits(maxImportRows: 3))
        do {
            _ = try await bridge.importPalace(
                at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))
            Issue.record("expected the row cap to reject this palace")
        } catch {
            let message = "\(error)"
            #expect(message.contains("maxImportRows"))
            #expect(message.contains("SQLite rows"))
        }
    }
}
