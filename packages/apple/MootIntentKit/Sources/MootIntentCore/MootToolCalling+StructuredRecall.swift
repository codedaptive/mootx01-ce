import Foundation
import ServingLib
import LocusKit  // defaultWingName

// MARK: - Structured recall extension

extension MootToolCalling {
    /// Recall drawers as platform-neutral values from `moot_memory_search`'s
    /// `structuredContent` block; `content` is absent on search rows and present
    /// only at memory-get depths. An empty query enumerates the default wing
    /// through `moot_memory_list` instead, because search requires a query. List
    /// rows carry `subject` but no excerpt or placement.
    ///
    /// A refused call, a lost call and a call never sent all answer `[]` here. Use
    /// `recallDrawersThrowingTransport` when the caller must tell an empty answer
    /// from a call that never got one.
    ///
    /// - Parameters:
    ///   - query: The free-text query sent to moot_memory_search. A query that
    ///     is empty after trimming takes the `moot_memory_list` path.
    ///   - publicOnly: When true, the arguments of whichever tool runs pass through
    ///     `ExportGate.scoped(_:)`, which sets filter:exportable (§6.2 serve-out
    ///     gate), so only public drawers are returned. Both tools read that filter.
    ///   - limit: Maximum hits to request (default 20). `moot_memory_search`
    ///     accepts 1...500; `moot_memory_list` (empty query) accepts 1...200.
    ///     A limit outside the tool's range is refused, and the call answers `[]`.
    public func recallDrawers(
        query: String,
        publicOnly: Bool = false,
        limit: Int = 20
    ) async -> [RecalledDrawer] {
        (try? await recallDrawersThrowingTransport(query: query, publicOnly: publicOnly, limit: limit)) ?? []
    }

    /// Recall drawers as `recallDrawers` does, but throw when no answer arrived.
    ///
    /// A refusal still answers `[]`: the substrate answered, and an empty result
    /// is its reply. A transport failure throws, so a caller cannot read a lost
    /// connection as an estate with no matching drawers. A call that never left
    /// the app reads as a transport failure here (`isTransportFailure`) and
    /// throws the same error.
    ///
    /// - Parameters: as for `recallDrawers`.
    /// - Throws: `IntentToolError.transportFailed` when the call got no answer
    ///   or was never sent.
    public func recallDrawersThrowingTransport(
        query: String,
        publicOnly: Bool = false,
        limit: Int = 20
    ) async throws -> [RecalledDrawer] {
        // Empty query: enumerate the default wing through `moot_memory_list`, in
        // memory_id byte order. Search needs a query, so the list is the only
        // enumeration. Its rows carry `memory_id` and `subject`, as search rows
        // do, but no excerpt. With publicOnly the list arguments take the same
        // export gate as search, so the list keeps only public drawers.
        if query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            var listArguments: [String: JSONValue] = [
                "wing": .string(defaultWingName),
                "limit": .integer(Int64(limit)),
            ]
            if publicOnly {
                listArguments = ExportGate.scoped(listArguments)
            }
            let result = await callTool("moot_memory_list", arguments: listArguments)
            return try decodeRecall(result)
        }
        var arguments: [String: JSONValue] = [
            "query": .string(query),
            "limit": .integer(Int64(limit)),
        ]
        if publicOnly {
            arguments = ExportGate.scoped(arguments)
        }
        let result = await callTool("moot_memory_search", arguments: arguments)
        return try decodeRecall(result)
    }

    /// Decodes one recall reply. A refusal answers `[]`; a transport or not-sent
    /// failure throws `transportFailed`.
    private func decodeRecall(_ result: IntentCallResult) throws -> [RecalledDrawer] {
        guard !result.isError else {
            if result.isTransportFailure { throw IntentToolError.transportFailed(result.text) }
            return []
        }
        return StructuredRecallResults.drawers(from: result.structured)
    }
}
