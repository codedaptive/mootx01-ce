import AriaMCPWire
import Foundation
import MootProductIdentity
import LocusKit
import GeniusLocusKit
import SubstrateTypes
import OSLog
import ServingLib

// MARK: - Dispatch

extension ToolDispatcher {
    /// Runs one `memory` tool call. `now` is the dispatch-boundary instant the
    /// call's writes capture at and its withdraws run at.
    ///
    /// A call is checked in this order and the first failure answers:
    /// `command`; the path guard on each path argument in the
    /// INTERFACE argument-table order; each other argument in that order, its
    /// type before its presence; `estateID` through `resolveHandle`; then the
    /// first estate read. A wrong-typed argument and a path-guard refusal throw
    /// the shared -32602 object; a storage failure is an `isError` result.
    func runMemoryTool(_ args: [String: JSONValue], now: Date) async throws -> JSONValue {
        // Guard: the memory tool is opt-in (MOOTX01_MEMORY_TOOL). The flag is
        // checked here as well as at tool projection, since a tool hidden from
        // tools/list can still be called by name.
        guard ToolProjection.memoryToolEnabled(environment: environment) else {
            return Self.errorResult(
                "memory tool is disabled; run `mootx01 enable memory-tool` to activate it")
        }
        guard case .string(let command) = args["command"] else {
            return Self.errorResult("Error: missing or invalid 'command' parameter")
        }
        do {
            switch command {
            case "view":        return try await memoryView(args)
            case "create":      return try await memoryCreate(args, now: now)
            case "str_replace": return try await memoryStrReplace(args, now: now)
            case "insert":      return try await memoryInsert(args, now: now)
            case "delete":      return try await memoryDelete(args, now: now)
            case "rename":      return try await memoryRename(args, now: now)
            default:
                return Self.errorResult("Error: unknown command \(command)")
            }
        } catch let failure as MemoryToolStorageFailure {
            Logging.stderr.log("memory \(command): \(failure.reply): \(failure.underlying)")
            return Self.errorResult(failure.reply)
        }
    }
}
