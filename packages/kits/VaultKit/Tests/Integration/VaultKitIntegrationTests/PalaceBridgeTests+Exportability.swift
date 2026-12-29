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
    // MARK: - Exportability-change security regression

    /// Security regression: a public→private exportability change on
    /// otherwise-unchanged content must NOT be suppressed by the
    /// content-idempotent skip guard.
    ///
    /// Step 1: Import with exportability=public → drawer written, exportability=public_.
    /// Step 2: Re-import, same body, exportability=private → must NOT skip; must
    ///         update the drawer and flip its exportability bit to private_.
    @Test("exportability public→private change on unchanged content is not skipped (codex 7c952932)")
    func exportabilityChangeNotSkipped() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = PalaceBridge(kit: kit)
        // The test's one instant for the imports and reads; after
        // openEstate's 1_767_225_600 open instant.
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        // Step 1: import with exportability=public.
        let publicPalace = try makePalaceDir(exportabilityLabel: "public")
        defer { try? FileManager.default.removeItem(at: publicPalace) }

        let first = try await bridge.importPalace(at: publicPalace, into: handle, now: now)
        #expect(first.drawersWritten == 1, "first import must write the drawer")
        #expect(first.drawersSkippedUnchanged == 0)

        let drawersAfterFirst = try await currentDrawersAll(kit: kit, handle: handle, now: now)
        #expect(drawersAfterFirst.count == 1)
        #expect(
            drawersAfterFirst[0].exportability == .public_,
            "drawer must be public_ after first import (exportability:public)"
        )

        // Step 2: re-import with same content but exportability=private.
        // The skip guard must NOT suppress this update.
        let privatePalace = try makePalaceDir(exportabilityLabel: "private")
        defer { try? FileManager.default.removeItem(at: privatePalace) }

        let second = try await bridge.importPalace(at: privatePalace, into: handle, now: now)
        #expect(
            second.drawersSkippedUnchanged == 0,
            "exportability public→private must NOT be skipped: \(second)"
        )
        #expect(
            second.drawersUpdated == 1,
            "exportability-only change must produce drawersUpdated=1"
        )

        // Verify the exportability bit flipped to private_.
        let drawersAfterSecond = try await currentDrawersAll(kit: kit, handle: handle, now: now)
        #expect(drawersAfterSecond.count == 1)
        #expect(
            drawersAfterSecond[0].exportability == .private_,
            "drawer must be private_ after re-import with exportability:private"
        )
    }

    /// Idempotency companion to `exportabilityChangeNotSkipped`: when both content
    /// and exportability are truly unchanged on re-import the skip guard must fire.
    ///
    /// This test uses a fresh two-step estate (no superseded predecessors) so the
    /// tombstone set is empty and `drawersSkippedUnchanged` is the only path that
    /// can absorb the row.
    @Test("re-import with unchanged exportability is counted as skipped-unchanged")
    func unchangedExportabilitySkipped() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = PalaceBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        // Step 1: import with exportability=private.
        let palace = try makePalaceDir(exportabilityLabel: "private")
        defer { try? FileManager.default.removeItem(at: palace) }

        let first = try await bridge.importPalace(at: palace, into: handle, now: now)
        #expect(first.drawersWritten == 1, "first import must write the drawer")

        // Step 2: re-import same palace (same content, same exportability=private).
        // Nothing changed — the skip guard must fire. The estate has exactly one
        // active drawer and no superseded predecessors, so the tombstone set is
        // empty and the unchanged guard is the only matching path.
        let second = try await bridge.importPalace(at: palace, into: handle, now: now)
        #expect(
            second.drawersSkippedUnchanged == 1,
            "truly-unchanged re-import must be counted as skipped-unchanged: \(second)"
        )
        #expect(second.drawersUpdated == 0)
    }
}
