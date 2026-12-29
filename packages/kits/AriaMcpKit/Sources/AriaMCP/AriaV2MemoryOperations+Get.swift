// The v2 memory operation `moot_memory_get` and its full row.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire
import ServingLib

extension AriaV2MemoryOperations {
    public func get(arguments: JSONValue) async throws -> JSONValue {
        try await get(AriaV2MemoryGetRequest(arguments: arguments))
    }

    public func get(_ request: AriaV2MemoryGetRequest) async throws -> JSONValue {
        let fetched: [AriaV2MemoryRecord]
        do {
            fetched = try await backend.get(request, context: context)
        } catch let failure as AriaV2MemoryPlacementUnavailable {
            return failure.refusal(tool: "moot_memory_get")
        }
        let records = fetched.filter(\.isAuthorized)
        guard !records.isEmpty else {
            return AriaV2Envelope.refusal(tool: "moot_memory_get", error: .init(
                code: "memory_not_found", message: "No authorized memory matched the requested reference.", retryable: false))
        }
        await context.usageLedger.recordDereferenced(records.map(\.memoryID), estateID: context.estateID, callerID: context.callerID, at: context.now())
        var rows: [JSONValue] = []
        var previews: [String] = []
        for record in records {
            if request.depth == .skim {
                let skim = try RecallSkim(original: record.content, limits: referenceExpansionLimits)
                var row: [String: JSONValue] = ["memory_id": .string(Self.id(record.memoryID)),
                    "fetch": Self.fetch(record.memoryID), "skim": skim.json]
                if let subject = record.subject { row["subject"] = .string(subject) }
                rows.append(.object(row))
                previews.append("\(Self.id(record.memoryID))\n\(skim.rendered)")
            } else {
                rows.append(Self.full(record, depth: request.depth, limits: referenceExpansionLimits))
            }
        }
        let data: JSONValue = .object(["memories": .array(rows)])
        let response = AriaV2Envelope.success(tool: "moot_memory_get", effect: .read, data: data, meta: Self.meta(), compactText: "Fetched \(records.count) authorized memories.")
        guard request.depth == .skim, var object = response.objectValue else { return response }
        // Already budgeted per record; the generic 512-scalar summary would
        // truncate the preview a second time and drop its flags/savings.
        object["content"] = .array([.object(["type": .string("text"), "text": .string(previews.joined(separator: "\n\n"))])])
        return .object(object)
    }

    private static func full(_ record: AriaV2MemoryRecord, depth: AriaV2MemoryDepth,
                             limits: ReferenceExpansionLimits) -> JSONValue {
        var result: [String: JSONValue] = ["memory_id": .string(id(record.memoryID)), "fetch": fetch(record.memoryID)]
        if let subject = record.subject { result["subject"] = .string(subject) }
        if depth != .subject { result["distilled"] = .string(RecallDistillation.render(record.content, limits: limits)) }
        if depth == .full {
            result["content"] = .string(record.content)
            result["placement"] = .object(["wing": .string(record.wing), "room": .string(record.room)])
            result["filed_at"] = .string(Self.iso8601(record.filedAt))
            result["event_time"] = .string(Self.iso8601(record.eventTime))
            result["state"] = .string(record.state)
            result["trust"] = .string(record.trust)
            result["sensitivity"] = .string(record.sensitivity)
            result["exportability"] = .string(record.exportability)
            result["confirmation"] = .string(record.confirmation)
            result["lineage_id"] = .string(id(record.lineageID))
            // Tunnel rows: active linked tunnels, sensitivity-filtered, capped at 50.
            // Always present at depth:full (empty array when no active tunnels are linked).
            // depth:subject and depth:distilled carry no tunnels — those depths omit this key.
            result["tunnels"] = .array(record.tunnels.map { t in
                var row: [String: JSONValue] = [
                    "tunnel_id": .string(Self.id(t.tunnelID)),
                    "kind": .string(t.kind),
                    "lifecycle": .string(t.lifecycle),
                ]
                if let far = t.farEndpointID {
                    row["far_endpoint_id"] = .string(Self.id(far))
                }
                return .object(row)
            })
        }
        return .object(result)
    }
}
