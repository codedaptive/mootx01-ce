import AriaMCPWire
import Foundation
import MootProductIdentity
import LocusKit
import GeniusLocusKit
import SubstrateTypes
import OSLog

extension ToolDispatcher {
    // MARK: - Path and storage helpers

    /// Convert a path to a unique room name for the adapter wing.
    /// /memories/foo.txt → "foo.txt", /memories/sub/bar.txt → "sub/bar.txt"
    func memRoomForPath(_ path: String) -> String {
        let relative = MemoryToolText.droppingPrefixBytes(path, memoriesRoot.utf8.count + 1)
        return relative.isEmpty ? "root" : relative
    }

    /// Sensitivity gate for the `memory` surface: only Normal-tier drawers
    /// (adjective sensitivity `.normal` / `.elevated`) are visible. `memory`
    /// is a bulk, path-addressed read/write surface with no grant ceremony,
    /// so it matches BitmapEvaluator's default no-claims recall posture
    /// (`.sensitivityAtMost(.elevated)`, data-movement privacy tiers): `.restricted`
    /// and `.secret` drawers neither list nor resolve here. The adjective
    /// axis is the access-gate-relevant tier (spec § 12.4, the memory
    /// adapter's fixed no-grant read posture); the provenance sensitivity
    /// axis is deliberately NOT consulted.
    private func isMemoryAdapterVisible(_ drawer: Drawer) -> Bool {
        drawer.tombstonedAt == nil && !drawer.isKnewPast && !drawer.isTerminal
            && drawer.adjectiveSensitivity.isBulkExportable
    }

    /// Runs one estate read of the memories wing; any throw becomes the wing
    /// storage-failure reply.
    private func memRead<T>(_ body: () async throws -> T) async throws -> T {
        do { return try await body() } catch {
            throw MemoryToolStorageFailure(
                reply: "Error: storage failure while reading the memories wing", underlying: error)
        }
    }

    /// Files `frame` for `path` at the dispatch instant `now`; any throw becomes the filing storage-failure reply.
    func memFile(_ frame: CaptureFrame, path: String, in estate: EstateHandle, now: Date) async throws {
        do { _ = try await kit.capture(estate, frame, mode: .regular, now: now) } catch {
            throw MemoryToolStorageFailure(
                reply: "Error: storage failure while filing \(path)", underlying: error)
        }
    }

    /// Withdraws the drawer `rowID` filed for `path` at the dispatch instant
    /// `now`; any throw becomes the withdraw storage-failure reply.
    func memWithdraw(_ rowID: RowID, reason: String, path: String, in estate: EstateHandle, now: Date) async throws {
        do { try await kit.withdraw(estate, WithdrawFrame(rowID: rowID, reason: reason), now: now) } catch {
            throw MemoryToolStorageFailure(
                reply: "Error: storage failure while withdrawing \(path)", underlying: error)
        }
    }

    /// Find an active, normally recallable drawer by wing="memories" + room
    /// matching the path.
    func findMemDrawer(_ path: String, in estate: EstateHandle) async throws -> Drawer? {
        let room = memRoomForPath(path)
        return try await memRead {
            let all = try await kit.allDrawers(in: estate, hydrationLevel: .full, limit: nil)
            let nodeNames = try await kit.resolveNodeNames(estate, parentNodeIds: all.map(\.parentNodeId))
            return all.first {
                isMemoryAdapterVisible($0)
                && nodeNames[$0.parentNodeId]?.wing == memoryAdapterWing
                && nodeNames[$0.parentNodeId]?.room == room
            }
        }
    }

    /// List all active, normally recallable drawers in the adapter wing.
    func listMemDrawers(in estate: EstateHandle) async throws -> [(drawer: Drawer, room: String)] {
        try await memRead {
            let all = try await kit.allDrawers(in: estate, hydrationLevel: .structured, limit: nil)
            let nodeNames = try await kit.resolveNodeNames(estate, parentNodeIds: all.map(\.parentNodeId))
            return all.compactMap { d -> (Drawer, String)? in
                guard isMemoryAdapterVisible(d),
                      let names = nodeNames[d.parentNodeId],
                      names.wing == memoryAdapterWing
                else { return nil }
                return (d, names.room)
            }
        }
    }

    /// Reconstruct virtual path from a drawer's room name.
    func memVPathFromRoom(_ room: String) -> String {
        return "\(memoriesRoot)/\(room)"
    }

    /// The capture frame every memory-tool write files: the adapter wing, the
    /// server's default embedding model id, and `sensitivity`.
    func memFrame(content: String, room: String, sensitivity: AdjectiveSensitivity) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .actuator,
            room: room,
            latticeAnchor: .udc("000"),
            addedBy: serverIdentity,
            embeddingModelID: Self.defaultEmbeddingModelID,
            sensitivity: sensitivity,
            provenanceChannel: .mcpAgent,
            sourceType: .imported,
            wing: memoryAdapterWing
        )
    }
}
