import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

/// Strict, typed v2 estate diagnostics.  The selected registry/transport
/// owner wires this service; this file owns no catalog or dispatch path.
public struct AriaV2EstateDiagnostics: Sendable {
    private let provider: any AriaV2EstateDiagnosticsProvider
    private let context: AriaV2EstateDiagnosticsContext

    public init(
        provider: any AriaV2EstateDiagnosticsProvider,
        context: AriaV2EstateDiagnosticsContext
    ) {
        self.provider = provider
        self.context = context
    }

    public func ping(arguments: JSONValue) async throws -> JSONValue {
        let request = try AriaV2EstateDiagnosticsRequest(arguments: arguments)
        try validate(request)
        if let refusal = await context.accessGate.admit(.estatePing, context: context) {
            return AriaV2Envelope.refusal(tool: AriaV2EstateDiagnosticOperation.estatePing.rawValue, error: refusal)
        }
        switch try await provider.ping(context: context) {
        case .mounted(let data):
            return success(.estatePing, data: data.json)
        case .refusal(let refusal):
            return AriaV2Envelope.refusal(tool: AriaV2EstateDiagnosticOperation.estatePing.rawValue, error: refusal)
        }
    }

    public func status(arguments: JSONValue) async throws -> JSONValue {
        try await execute(.estateStatus, arguments: arguments) {
            try await self.provider.status(context: self.context).json
        }
    }

    public func map(arguments: JSONValue) async throws -> JSONValue {
        do {
            return try await execute(.estateMap, arguments: arguments) {
                try await self.provider.map(context: self.context).json
            }
        } catch is AriaV2EstateMapPlacementUnavailable {
            return AriaV2Envelope.refusal(
                tool: AriaV2EstateDiagnosticOperation.estateMap.rawValue,
                error: AriaV2EstateMapPlacementUnavailable.refusal)
        }
    }

    public func drainStatus(arguments: JSONValue) async throws -> JSONValue {
        try await execute(.drainStatus, arguments: arguments) {
            try await self.provider.drains(context: self.context).json
        }
    }

    public func rebuildStatus(arguments: JSONValue) async throws -> JSONValue {
        try await execute(.rebuildStatus, arguments: arguments) {
            try await self.provider.rebuild(context: self.context).json
        }
    }

    public func timingReport(arguments: JSONValue) async throws -> JSONValue {
        try await execute(.timingReport, arguments: arguments) {
            try await self.provider.timing(context: self.context).json
        }
    }

    private func execute(
        _ operation: AriaV2EstateDiagnosticOperation,
        arguments: JSONValue,
        body: () async throws -> JSONValue
    ) async throws -> JSONValue {
        let request = try AriaV2EstateDiagnosticsRequest(arguments: arguments)
        try validate(request)
        if let refusal = await context.accessGate.admit(operation, context: context) {
            return AriaV2Envelope.refusal(tool: operation.rawValue, error: refusal)
        }
        return success(operation, data: try await body())
    }

    private func validate(_ request: AriaV2EstateDiagnosticsRequest) throws {
        guard request.estateID == nil || request.estateID == context.estateID else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "The requested estate is not available to this caller.")
        }
    }

    private func success(_ operation: AriaV2EstateDiagnosticOperation, data: JSONValue) -> JSONValue {
        return AriaV2Envelope.success(
            tool: operation.rawValue,
            effect: .read,
            data: data,
            meta: [
                "completeness": .string("incomplete"),
                "server_identity": .string(context.serverIdentity),
                "session_id": .string(context.sessionID),
                "observed_at": .string(Self.timestamp(context.now())),
            ],
            compactText: "\(operation.rawValue) completed for estate \(context.estateID.uuidString.lowercased()).")
    }

    private static func timestamp(_ date: Date) -> String {
        ISO8601DateFormatter().string(from: date)
    }
}
