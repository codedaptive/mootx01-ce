// AriaV2Orchestration.swift — the four typed orchestration operations.

import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2Orchestration: Sendable {
    private let provider: any AriaV2OrchestrationProvider
    let context: AriaV2OrchestrationContext

    public init(provider: any AriaV2OrchestrationProvider, context: AriaV2OrchestrationContext) {
        self.provider = provider; self.context = context
    }

    public func synthesize(arguments: JSONValue) async throws -> JSONValue {
        try await synthesize(AriaV2SynthesizeRequest(arguments: arguments))
    }

    public func synthesize(_ request: AriaV2SynthesizeRequest) async throws -> JSONValue {
        try validate(request.estateID)
        let data: AriaV2SynthesisData
        do {
            data = try await provider.synthesize(request, context: context)
        } catch let error as JSONRPCError {
            throw error
        } catch {
            return orchestrationUnavailable(.synthesize)
        }
        return response(.synthesize, data: data.json)
    }

    /// Evaluation intentionally stops after producing candidates.  It never
    /// calls confirmation; promotion requires a separate explicit tool call.
    public func runMigration(arguments: JSONValue) async throws -> JSONValue {
        try await runMigration(try AriaV2RunMigrationRequest(arguments: arguments))
    }

    public func runMigration(_ request: AriaV2RunMigrationRequest) async throws -> JSONValue {
        try validate(request.estateID)
        let data: AriaV2MigrationData
        do {
            data = try await provider.runMigration(request, context: context)
        } catch let error as JSONRPCError {
            throw error
        } catch {
            return orchestrationUnavailable(.runMigration)
        }
        let confirmation = AriaV2MigrationConfirmation.run(arguments: request.arguments, server: data.json)
        return response(.runMigration, data: confirmation.data, text: confirmation.text)
    }

    public func confirmMigration(arguments: JSONValue) async throws -> JSONValue {
        try await confirmMigration(try AriaV2ConfirmMigrationRequest(arguments: arguments))
    }

    public func confirmMigration(_ request: AriaV2ConfirmMigrationRequest) async throws -> JSONValue {
        try validate(request.estateID)
        let data: AriaV2MigrationConfirmationData
        do {
            data = try await provider.confirmMigration(request, context: context)
        } catch let error as AriaV2OrchestrationLowerError {
            guard case .migrationConfirmationRefused(let action) = error else {
                return orchestrationUnavailable(.confirmMigration)
            }
            // The one refusal that names its cause: the text is CognitionKit's,
            // and the same call cannot succeed, so it is not retryable.
            return AriaV2Envelope.refusal(tool: AriaV2OrchestrationOperation.confirmMigration.rawValue, error: .init(
                code: "orchestration_unavailable",
                message: action,
                retryable: false))
        } catch let error as JSONRPCError {
            throw error
        } catch {
            return orchestrationUnavailable(.confirmMigration)
        }
        let confirmation = AriaV2MigrationConfirmation.confirm(arguments: request.arguments, server: try data.verifiedJSON())
        return response(.confirmMigration, data: confirmation.data, text: confirmation.text)
    }

    public func federatedSearch(arguments: JSONValue) async throws -> JSONValue {
        try await federatedSearch(try AriaV2FederatedSearchRequest(arguments: arguments))
    }

    public func federatedSearch(_ request: AriaV2FederatedSearchRequest) async throws -> JSONValue {
        if let requester = request.requesterEstateID, requester != context.estateID {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: "The requested estate is not available to this caller.")
        }
        let data: AriaV2FederatedSearchData
        do {
            data = try await provider.federatedSearch(request, context: context)
        } catch let error as JSONRPCError {
            throw error
        } catch {
            return orchestrationUnavailable(.federatedSearch)
        }
        return response(.federatedSearch, data: data.json)
    }
}
