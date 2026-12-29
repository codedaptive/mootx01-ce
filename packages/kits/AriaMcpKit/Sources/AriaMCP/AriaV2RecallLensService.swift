// AriaV2RecallLensService.swift — the recall and lens envelope projection.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib

public struct AriaV2RecallLensService: Sendable {
    public let authority: any AriaV2RecallLensAuthority
    public init(authority: any AriaV2RecallLensAuthority) { self.authority = authority }
    public func execute(tool: String, arguments: JSONValue) async throws -> JSONValue {
        let request = try AriaV2RecallLensRequest(tool: tool, arguments: arguments)
        do {
            let outcome = try await authority.execute(request)
            let meta = outcome.meta.merging(["completeness": .string("incomplete")]) { _, service in service }
            return AriaV2Envelope.success(tool: request.operation.rawValue, effect: .read, data: outcome.data, meta: meta, compactText: outcome.compactText)
        } catch let error as JSONRPCError {
            // A bad argument is the CALLER's error and must reach them as one,
            // with the path and the allowed values, so they can fix the call
            // rather than retry it. AriaV2GeniusLocusRecallLensAuthority raises exactly that for an unknown
            // preset, window, composition (carrying the allowed list) and filter:
            // a blanket catch here would flatten all four into "unavailable",
            // which reads as an estate problem and invites a pointless retry.
            throw error
        } catch {
            // Anything else genuinely is the estate failing to serve the call.
            // Absent and inaccessible deliberately collapse here, so the
            // caller cannot use the refusal as an existence oracle.
            return AriaV2Envelope.refusal(tool: request.operation.rawValue, error: .init(code: "recall_unavailable", message: "The requested recall or lens operation is unavailable in the selected estate.", retryable: false))
        }
    }
}
