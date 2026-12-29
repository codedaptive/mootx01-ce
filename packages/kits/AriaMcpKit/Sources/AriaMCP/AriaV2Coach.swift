/// V2 coaching engine — section 12.5 trigger detection.
///
/// Implements the six coaching triggers from ARIA_MCP_INTERFACE.md §12.5 for
/// the v2 surface. Trigger order, trigger conditions, and hint text are part of
/// the wire contract.
///
/// ## Trigger table (§12.5)
///
/// | Tool                   | Trigger                                         |
/// |------------------------|-------------------------------------------------|
/// | moot_memory_search     | no query, query over 200 chars, or zero results |
/// | moot_file_memory       | content over 4,000 chars or duplicate result    |
/// | moot_erase_memory      | confirmation absent or false                    |
/// | moot_migration_confirm | disqualified branch result                      |
/// | moot_link_memories     | unresolved IDs                                  |
/// | any lens               | zero results                                    |
///
/// Hints never attach to error results (isError:true). First match wins.
///
/// ## Implementation note on confirmation/erase
///
/// The v2 decoder rejects `moot_erase_memory` when `confirmation` is absent
/// or false (returns invalidParams before reaching the coaching path). In
/// practice the confirmation trigger cannot fire on v2 as long as the decoder
/// enforces strict validation. The check is present for spec completeness and
/// will activate if the decoder is ever relaxed.
import AriaMCPWire
import ServingLib

/// `internal` because `AriaSurfaceRequest` is internal to AriaMCP — this enum
/// is an intra-module helper called only from `ariaV2ProductionRegistrations.swift`.
enum AriaV2Coach {

    // MARK: - Entry point

    /// Return a coaching hint for the given v2 tool call and result, or `nil`
    /// when no trigger fires.
    ///
    /// Called at the v2 dispatcher choke point AFTER `recordCall` and the
    /// operation result is available. The first matching trigger wins.
    static func coachingHint(
        request: AriaSurfaceRequest,
        result: JSONValue
    ) -> String? {
        // Hints never attach to error results. isError:true signals a refusal.
        if case .object(let env) = result, case .bool(true) = env["isError"] {
            return nil
        }

        switch request {
        case .memorySearch(let req):
            return hintForMemorySearch(req: req, result: result)
        case .fileMemory(let req):
            return hintForFileMemory(content: req.content, result: result)
        case .eraseMemory(let req):
            return hintForErase(confirmation: req.confirmation)
        case .migrationConfirm:
            return hintForMigrationConfirm(result: result)
        case .linkMemories:
            return hintForLinkMemories(result: result)
        // Any recall-lens request (the recall verbs and the moot_lens_* tools) routes
        // through recallLens.
        case .recallLens:
            return hintForLensZeroResults(result: result)
        default:
            return nil
        }
    }
}
