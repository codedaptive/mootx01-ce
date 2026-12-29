import Foundation
import OSLog
import QueueKit

extension PalacePump {
    /// Drain the four-noun queue, writing each job's call to MemPalace and
    /// verifying it by the noun's read tool. Paces by `delayPerItem`. Each
    /// drained job is completed in the queue, so a re-drain after a crash only
    /// re-processes jobs still in `new/`. Returns one result per drained job.
    public func drainItems() async throws -> [PalacePumpItemResult] {
        var results: [PalacePumpItemResult] = []
        while true {
            let claimed = try await queue.drain(limit: QueueClaim.defaultBatchLimit)
            if claimed.isEmpty { break }
            for (job, _) in claimed {
                let result = try await processItemJob(job)
                results.append(result)
                try await queue.reply(
                    to: job.id,
                    status: result.drawerID == nil ? .blocked : .done,
                    artifacts: result.drawerID.map { [ArtifactRef.filePath($0)] } ?? [])
                if delayPerItem > 0 {
                    try? await Task.sleep(nanoseconds: UInt64(delayPerItem * 1_000_000_000))
                }
            }
        }
        return results
    }

    /// Write one four-noun job's call and verify it by the noun's read tool.
    ///
    /// Security: the tool name is re-validated against the write-tool allowlist
    /// before every invocation. A persisted payload whose `call.tool` names any
    /// tool outside the four write tools is rejected with a logged error and
    /// counted as a failure — it is never forwarded to the MCP server. This
    /// prevents a tampered queue job from invoking arbitrary MemPalace tools
    /// (e.g. erase or admin tools) during drain.
    private func processItemJob(_ job: Job) async throws -> PalacePumpItemResult {
        let decoded = try JSONDecoder().decode(PalaceItemJobPayload.self, from: job.payload)
        let call = decoded.call

        // Allowlist check: only the four canonical write tools are permitted.
        // The tool name was embedded in the payload when the job was enqueued;
        // it could have been tampered with on disk between enqueue and drain.
        let allowedWriteTools: Set<String> = [
            PalacePumpMapping.addDrawerTool,
            PalacePumpMapping.createTunnelTool,
            PalacePumpMapping.kgAddTool,
            PalacePumpMapping.diaryWriteTool,
        ]
        guard allowedWriteTools.contains(call.tool) else {
            Self.log.error(
                "refusing persisted tool '\(call.tool, privacy: .public)' for '\(decoded.sourceID, privacy: .public)' — not in write allowlist")
            return PalacePumpItemResult(sourceKey: decoded.sourceID, drawerID: nil, verified: false)
        }

        let args = call.arguments.mapValues(\.foundationValue)
        let writeResult: MCPCallResult
        do {
            writeResult = try await client.callTool(call.tool, arguments: args)
        } catch {
            Self.log.error("\(call.tool, privacy: .public) for '\(decoded.sourceID, privacy: .public)' threw: \(String(describing: error), privacy: .public)")
            return PalacePumpItemResult(sourceKey: decoded.sourceID, drawerID: nil, verified: false)
        }
        let idKey = PalaceResponseParsing.assignedIDKey(for: decoded.noun)
        guard let assignedID = PalaceResponseParsing.parseAssignedID(textBlocks: writeResult.textBlocks, idKey: idKey) else {
            Self.log.error("\(call.tool, privacy: .public) for '\(decoded.sourceID, privacy: .public)' returned no \(idKey, privacy: .public)")
            return PalacePumpItemResult(sourceKey: decoded.sourceID, drawerID: nil, verified: false)
        }
        let verified = await verifyItem(noun: decoded.noun, assignedID: assignedID, body: decoded.body, call: call)
        return PalacePumpItemResult(sourceKey: decoded.sourceID, drawerID: assignedID, verified: verified)
    }

    /// Verify one written item landed, by reading it back with the noun's own
    /// MemPalace read tool. Any error or mismatch is a failed verification
    /// (never thrown — a non-verifying item is recorded, not fatal):
    ///   - drawer → get_drawer(drawer_id): id matches and the stored content's
    ///     body (envelope stripped) equals the source body.
    ///   - tunnel → list_tunnels(wing): our tunnel id is present.
    ///   - kgFact → kg_query(entity: subject): the clean subject+predicate+
    ///     object triple came back (MemPalace lowercases predicates and maps
    ///     spaces to underscores, so the predicate is normalized for compare).
    ///   - diary → diary_read(agent_name): an entry whose body (envelope
    ///     stripped) equals the source body is present.
    private func verifyItem(noun: PalaceNoun, assignedID: String, body: String, call: PalaceCall) async -> Bool {
        do {
            switch noun {
            case .drawer:
                let fetch = try await client.callTool(PalacePumpMapping.getDrawerTool, arguments: ["drawer_id": assignedID])
                let fetched = try PalaceResponseParsing.parseGetDrawer(textBlocks: fetch.textBlocks)
                guard fetched.drawerID == assignedID else { return false }
                return (try? PalacePayloadEnvelope.decodeFields(content: fetched.content).body) == body
            case .tunnel:
                var args: [String: Any] = [:]
                if let wing = call.arguments["source_wing"]?.stringValue { args["wing"] = wing }
                let result = try await client.callTool("mempalace_list_tunnels", arguments: args)
                return Self.anyArrayContains(textBlocks: result.textBlocks, key: "id", equals: assignedID)
            case .kgFact:
                guard let subject = call.arguments["subject"]?.stringValue,
                      let predicate = call.arguments["predicate"]?.stringValue,
                      let object = call.arguments["object"]?.stringValue else { return false }
                let normalized = predicate.lowercased().replacingOccurrences(of: " ", with: "_")
                let result = try await client.callTool("mempalace_kg_query", arguments: ["entity": subject])
                return Self.factsContain(textBlocks: result.textBlocks, predicate: normalized, object: object)
            case .diaryEntry:
                guard let agent = call.arguments["agent_name"]?.stringValue else { return false }
                let result = try await client.callTool("mempalace_diary_read", arguments: ["agent_name": agent])
                return Self.diaryContains(textBlocks: result.textBlocks, body: body)
            }
        } catch {
            return false
        }
    }
}
