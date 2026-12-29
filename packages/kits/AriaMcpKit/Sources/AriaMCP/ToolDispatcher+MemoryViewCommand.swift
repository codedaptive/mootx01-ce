import AriaMCPWire
import Foundation
import MootProductIdentity
import LocusKit
import GeniusLocusKit
import SubstrateTypes
import OSLog
import ServingLib

extension ToolDispatcher {
    // MARK: - Commands

    func memoryView(_ args: [String: JSONValue]) async throws -> JSONValue {
        let path = try validateMemPath(args)
        let estate = try resolveHandle(args)

        // Directory view.
        if MemoryToolText.same(path, memoriesRoot) || MemoryToolText.same(path, memoriesRoot + "/") {
            let drawers = try await listMemDrawers(in: estate)
            var listing = ["4.0K\t\(memoriesRoot)"]
            var seenDirs: Set<String> = []
            for (_, room) in drawers {
                let vp = memVPathFromRoom(room)
                listing.append("1.0K\t\(vp)")
                let parts = MemoryToolText.pathSegments(MemoryToolText.droppingPrefixBytes(vp, memoriesRoot.utf8.count + 1))
                if parts.count > 1 {
                    let parent = "\(memoriesRoot)/\(parts[0])"
                    if seenDirs.insert(parent).inserted {
                        listing.insert("4.0K\t\(parent)", at: 1)
                    }
                }
            }
            return Self.textResult(
                "Here're the files and directories up to 2 levels deep in \(path), "
                + "excluding hidden items and node_modules:\n"
                + listing.joined(separator: "\n"))
        }

        // File view.
        guard let drawer = try await findMemDrawer(path, in: estate) else {
            // Subdirectory?
            let drawers = try await listMemDrawers(in: estate)
            let prefix = MemoryToolText.hasSuffix(path, "/") ? path : path + "/"
            let children = drawers.filter { MemoryToolText.hasPrefix(memVPathFromRoom($0.room), prefix) }
            if !children.isEmpty {
                var listing = ["4.0K\t\(path)"]
                for c in children { listing.append("1.0K\t\(memVPathFromRoom(c.room))") }
                return Self.textResult(
                    "Here're the files and directories up to 2 levels deep in \(path), "
                    + "excluding hidden items and node_modules:\n"
                    + listing.joined(separator: "\n"))
            }
            return Self.errorResult("The path \(path) does not exist. Please provide a valid path.")
        }

        var lines = MemoryToolText.lines(drawer.content)
        var startOffset = 1

        switch Self.parseViewRange(args["view_range"]) {
        case .wholeFile:
            break
        case .refused:
            return Self.errorResult("Error: Invalid `view_range` parameter: elements must be integers")
        case .range(let start, let end):
            // All arithmetic stays in Int64 and both bounds are clamped to the
            // line count before indexing, so no value of start or end traps.
            let n = Int64(lines.count)
            let s = max(1, start)
            let e = end == -1 ? n : min(max(end, 0), n)
            if s <= n && s - 1 <= e {
                lines = Array(lines[Int(s - 1)..<Int(e)])
                startOffset = Int(s)
            }
        }

        if lines.count > 999_999 {
            return Self.errorResult("File \(path) exceeds maximum line limit of 999,999 lines.")
        }

        let numbered = lines.enumerated().map { i, line in
            String(format: "%6d\t%@", i + startOffset, line)
        }
        return Self.textResult(
            "Here's the content of \(path) with line numbers:\n" + numbered.joined(separator: "\n"))
    }
}
