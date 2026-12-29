import AriaMCPWire
import Foundation
import MootProductIdentity
import LocusKit
import GeniusLocusKit
import SubstrateTypes
import OSLog
import ServingLib

extension ToolDispatcher {
    func memoryDelete(_ args: [String: JSONValue], now: Date) async throws -> JSONValue {
        let path = try validateMemPath(args)
        if MemoryToolText.same(path, memoriesRoot) || MemoryToolText.same(path, memoriesRoot + "/") {
            return Self.errorResult("Error: Cannot delete the memory root directory")
        }
        let estate = try resolveHandle(args)

        if let drawer = try await findMemDrawer(path, in: estate) {
            try await memWithdraw(drawer.id, reason: "memory delete: \(path)", path: path, in: estate, now: now)
            memLog.info("memory delete: \(path, privacy: .private)")
            return Self.textResult("Successfully deleted \(path)")
        }

        // Recursive directory delete.
        let drawers = try await listMemDrawers(in: estate)
        let prefix = MemoryToolText.hasSuffix(path, "/") ? path : path + "/"
        let children = drawers.filter { MemoryToolText.hasPrefix(memVPathFromRoom($0.room), prefix) }
        if children.isEmpty {
            return Self.errorResult("Error: The path \(path) does not exist")
        }
        for child in children {
            try await memWithdraw(
                child.drawer.id, reason: "memory delete (recursive): \(path)",
                path: memVPathFromRoom(child.room), in: estate, now: now)
        }
        memLog.info("memory delete (recursive): \(path, privacy: .private) — \(children.count) drawers")
        return Self.textResult("Successfully deleted \(path)")
    }

    func memoryRename(_ args: [String: JSONValue], now: Date) async throws -> JSONValue {
        let oldPath = try validateMemPath(args, key: "old_path")
        let newPath = try validateMemPath(args, key: "new_path")
        if MemoryToolText.same(oldPath, memoriesRoot) {
            return Self.errorResult("Error: Cannot rename the memory root directory")
        }
        let estate = try resolveHandle(args)
        guard let drawer = try await findMemDrawer(oldPath, in: estate) else {
            return Self.errorResult("Error: The path \(oldPath) does not exist")
        }
        if let _ = try await findMemDrawer(newPath, in: estate) {
            return Self.errorResult("Error: The destination \(newPath) already exists")
        }

        // Supersede with new path: capture same content under new room, withdraw
        // old, carrying the source drawer's tier forward.
        try await memFile(
            memFrame(content: drawer.content, room: memRoomForPath(newPath), sensitivity: drawer.adjectiveSensitivity),
            path: newPath, in: estate, now: now)
        try await memWithdraw(
            drawer.id, reason: "memory rename: \(oldPath) → \(newPath)", path: oldPath, in: estate, now: now)
        memLog.info("memory rename: \(oldPath, privacy: .private) → \(newPath, privacy: .private)")
        return Self.textResult("Successfully renamed \(oldPath) to \(newPath)")
    }
}
