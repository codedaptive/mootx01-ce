// How the v2 mutations resolve a memory id to a drawer under the caller's ceiling.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import SubstrateTypes

extension AriaV2MemoryMutations {
    /// Sentinel thrown when a memory is absent or above the caller's sensitivity
    /// ceiling. The caller sees a uniform `memory_not_found` refusal for both
    /// cases so neither can oracle the other.
    struct MemoryNotFoundError: Error {}

    /// Resolve the physical storage ID through a sensitivity ceiling check.
    /// Delegates to `gatedDrawer` and returns the stored ID spelling.
    func gatedStoredMemoryID(_ memoryID: UUID) async throws -> String {
        try await gatedDrawer(memoryID).id
    }

    /// Returns the `Drawer` whose stored identity matches `memoryID` (through
    /// `identifiedDrawer`) and whose sensitivity adjective is at or below the
    /// caller's ceiling.
    /// Throws `MemoryNotFoundError` for absent IDs and for above-ceiling IDs alike
    /// (oracle-closure: the two cases are indistinguishable to the caller).
    ///
    /// Uses the lifecycle-agnostic `getDrawers(ids:hydrationLevel:)` — not
    /// `getDrawers(ids:matchingFrame:)` — so that write operations on
    /// non-active rows (e.g. reject on contested, confirm on active, withdraw
    /// on any state) are not excluded by lifecycle filters. Only the sensitivity
    /// adjective is gated here; lifecycle validity is enforced by the lower kit,
    /// except that `update` and `confirm` read the returned drawer to refuse a
    /// non-user caller's confirm of a proposal.
    ///
    /// `.structured` hydration is used (not `.bitmapOnly`) so that `parentNodeId`
    /// is available when the caller needs it for placement (e.g. `link`).
    /// This is the ONLY ceiling check for MEMORY target resolution — all four of
    /// `update`, `confirm`, `gatedStoredMemoryID` and `link` route through here; the tombstone does
    /// not, its unlock check runs in the storage transaction. The `review` function
    /// applies its own separate two-part TUNNEL rule (the tunnel's own
    /// sensitivity, then each non-nil endpoint, which must resolve to a drawer
    /// within the ceiling). Those checks live in `review` and do not go through
    /// this helper.
    func gatedDrawer(_ memoryID: UUID) async throws -> Drawer {
        let match = try await identifiedDrawer(memoryID)
        // Above-ceiling rows are treated as absent so the caller cannot
        // distinguish a restricted row from a missing one (oracle-closure).
        guard match.adjectiveSensitivity.rawValue <= context.maximumSensitivity.rawValue else {
            throw MemoryNotFoundError()
        }
        return match
    }

    /// Returns the `Drawer` whose stored identity matches `memoryID`, gated
    /// only by the exportable-only posture (a non-public row is absent to an
    /// exportable-only caller). Throws `MemoryNotFoundError` when nothing
    /// matches. No sensitivity check: the tombstone (`erase`) resolves through
    /// here and passes the caller's unlock to the storage transaction, where
    /// a record above it is skipped and counted (LOCUSKIT_SPEC § B-8c). Every
    /// other write resolves through `gatedDrawer`.
    func identifiedDrawer(_ memoryID: UUID) async throws -> Drawer {
        let rows = try await kit.getDrawers(in: handle, ids: LocusID.spellings(memoryID), hydrationLevel: .structured)
        let memoryKey = LocusID.key(memoryID.uuidString)
        guard let match = rows.first(where: { LocusID.key($0.id) == memoryKey }) else {
            throw MemoryNotFoundError()
        }
        guard !context.exportableOnly || match.exportability == .public_ else {
            throw MemoryNotFoundError()
        }
        return match
    }
}
