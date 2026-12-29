// AriaV2LensLowerService.swift — the lens lower envelope projection.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib
import SubstrateML
import SubstrateTypes

/// Typed v2 envelope projection with an operational refusal distinct from a
/// malformed request.  It takes typed outcomes only, never rendered text.
public struct AriaV2LensLowerService: Sendable {
    public let authority: any AriaV2LensLowerAuthority
    public let context: AriaV2LensLower.Context

    public init(authority: any AriaV2LensLowerAuthority, context: AriaV2LensLower.Context) {
        self.authority = authority
        self.context = context
    }

    public func execute(_ request: AriaV2RecallLensRequest) async throws -> JSONValue {
        do {
            let outcome = try await authority.execute(request, context: context)
            return AriaV2Envelope.success(
                tool: request.operation.rawValue, effect: .read, data: outcome.data,
                meta: ["completeness": .string("incomplete")], compactText: outcome.compactText)
        } catch let failure as AriaV2LensLower.Failure {
            switch failure {
            case .refusal(let refusal):
                return AriaV2Envelope.refusal(tool: request.operation.rawValue, error: refusal)
            }
        }
    }
}
