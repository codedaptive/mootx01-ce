import AriaMCPWire
import Foundation
import MootProductIdentity
import LocusKit
import GeniusLocusKit
import SubstrateTypes
import OSLog
import ServingLib

extension ToolDispatcher {
    func memoryCreate(_ args: [String: JSONValue], now: Date) async throws -> JSONValue {
        let path = try validateMemPath(args)
        guard let fileText = try memStringArgument(args, "file_text") else {
            return Self.errorResult("Error: missing 'file_text' parameter")
        }
        // A memory file is never empty.
        if fileText.isEmpty {
            return Self.errorResult("Error: File content cannot be empty")
        }
        if fileText.utf8.count > maxFileSize {
            return Self.errorResult("Error: File content exceeds maximum size of \(maxFileSize) bytes")
        }
        let estate = try resolveHandle(args)
        if let _ = try await findMemDrawer(path, in: estate) {
            return Self.errorResult("Error: File \(path) already exists")
        }

        try await memFile(
            memFrame(content: fileText, room: memRoomForPath(path), sensitivity: .normal), path: path, in: estate, now: now)
        memLog.info("memory create: \(path, privacy: .private)")
        return Self.textResult("File created successfully at: \(path)")
    }

    func memoryStrReplace(_ args: [String: JSONValue], now: Date) async throws -> JSONValue {
        let path = try validateMemPath(args)
        guard let oldStr = try memStringArgument(args, "old_str") else {
            return Self.errorResult("Error: missing 'old_str' parameter")
        }
        let newStr = try memStringArgument(args, "new_str") ?? ""
        let estate = try resolveHandle(args)

        guard let drawer = try await findMemDrawer(path, in: estate) else {
            return Self.errorResult("Error: The path \(path) does not exist. Please provide a valid path.")
        }
        let content = drawer.content
        guard MemoryToolText.contains(content, oldStr) else {
            return Self.errorResult(
                "No replacement was performed, old_str `\(oldStr)` did not appear verbatim in \(path).")
        }
        if MemoryToolText.occurrences(of: oldStr, in: content) > 1 {
            let lineNums = MemoryToolText.lines(content)
                .enumerated().filter { MemoryToolText.contains($0.element, oldStr) }
                .map { String($0.offset + 1) }
            return Self.errorResult(
                "No replacement was performed. Multiple occurrences of old_str "
                + "`\(oldStr)` in lines: \(lineNums.joined(separator: ", ")). "
                + "Please ensure it is unique")
        }

        let newContent = MemoryToolText.replacingOccurrences(of: oldStr, with: newStr, in: content)
        // A replacement that empties the file is refused; nothing is written.
        if newContent.isEmpty {
            return Self.errorResult("Error: File content cannot be empty")
        }
        if newContent.utf8.count > maxFileSize {
            return Self.errorResult("Error: File content exceeds maximum size of \(maxFileSize) bytes")
        }
        // Carry the source drawer's tier forward: a re-capture with a hardcoded
        // .normal would downgrade elevated drawers on edit.
        try await memFile(
            memFrame(content: newContent, room: memRoomForPath(path), sensitivity: drawer.adjectiveSensitivity),
            path: path, in: estate, now: now)
        try await memWithdraw(drawer.id, reason: "memory str_replace supersession", path: path, in: estate, now: now)
        memLog.info("memory str_replace: \(path, privacy: .private)")
        return Self.textResult("The memory file has been edited.")
    }

    func memoryInsert(_ args: [String: JSONValue], now: Date) async throws -> JSONValue {
        let path = try validateMemPath(args)
        guard let insertLine = try memIntegerArgument(args, "insert_line") else {
            return Self.errorResult("Error: missing 'insert_line' parameter")
        }
        guard let insertText = try memStringArgument(args, "insert_text") else {
            return Self.errorResult("Error: missing 'insert_text' parameter")
        }
        let estate = try resolveHandle(args)

        guard let drawer = try await findMemDrawer(path, in: estate) else {
            return Self.errorResult("Error: The path \(path) does not exist")
        }

        // The content split on U+000A; the range is [0, line count].
        var lines = MemoryToolText.lines(drawer.content)
        guard insertLine >= 0, insertLine <= Int64(lines.count) else {
            return Self.errorResult(
                "Error: Invalid `insert_line` parameter: \(insertLine). "
                + "It should be within the range of lines of the file: [0, \(lines.count)]")
        }

        // Exactly one trailing U+000A is removed from the text, the rest is split on U+000A.
        let newLines = MemoryToolText.lines(MemoryToolText.droppingOneTrailingLineFeed(insertText))
        lines.insert(contentsOf: newLines, at: Int(insertLine))
        let newContent = lines.joined(separator: "\n")
        if newContent.utf8.count > maxFileSize {
            return Self.errorResult("Error: File content exceeds maximum size of \(maxFileSize) bytes")
        }

        // Carry the source drawer's tier forward: a re-capture with a hardcoded
        // .normal would downgrade elevated drawers on edit.
        try await memFile(
            memFrame(content: newContent, room: memRoomForPath(path), sensitivity: drawer.adjectiveSensitivity),
            path: path, in: estate, now: now)
        try await memWithdraw(drawer.id, reason: "memory insert supersession", path: path, in: estate, now: now)
        memLog.info("memory insert: \(path, privacy: .private)")
        return Self.textResult("The file \(path) has been edited.")
    }
}
