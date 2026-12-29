import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// Product adapter: the manager owns the one physical Tiny host and this
/// object owns only the estate's extraction recipe.
public struct RuntimeFactExtractor: FactExtractor {
    public let spec: FactExtractorModelSpec
    public var executionIdentity: String? { descriptor.packageID }
    private let manager: ModelRuntimeManager
    private let descriptor: ModelPackageDescriptor
    private let ownerID: String
    private let requestBytes: Int64

    public init(spec: FactExtractorModelSpec, manager: ModelRuntimeManager,
                descriptor: ModelPackageDescriptor, ownerID: String,
                requestBytes: Int64 = 0) {
        self.spec = spec; self.manager = manager; self.descriptor = descriptor
        self.ownerID = ownerID; self.requestBytes = requestBytes
    }

    /// The deadline of one Tiny request when the work budget states none, in
    /// seconds: 60 s for admission and prefill, plus 100 ms per output token
    /// the package allows, so a generation that runs to the output cap ends as
    /// that entry's incomplete output instead of failing the whole source on
    /// the deadline. Measured on the Core AI Tiny (q4, GPU): a runaway
    /// generation reached the 1,024-token cap in 68 s, beyond 60 s, while candle
    /// finished it inside 60 s. Rust:
    /// `default_deadline_millis`.
    public static func defaultDeadlineSeconds(outputLimit: Int) -> TimeInterval {
        60 + Double(max(0, outputLimit)) / 10
    }

    public func generatePrompt(_ prompt: String, budget: FactWorkBudget) async throws -> String {
        guard !prompt.isEmpty, budget.maximumInputTokens > 0,
              budget.maximumChunks > 0, budget.maximumFacts > 0 else {
            throw FactExtractionError.invalidRequest("empty shaped prompt or work bound")
        }
        let deadline = budget.deadlineUnixMilliseconds.map {
            Date(timeIntervalSince1970: Double($0) / 1000)
        } ?? Date().addingTimeInterval(Self.defaultDeadlineSeconds(outputLimit: descriptor.outputLimit))
        guard deadline > Date() else { throw FactExtractionError.timedOut("shaped request deadline elapsed") }
        let lease = try await admit(deadline: deadline)
        do {
            let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
            // The request's deadline travels in the budget the engine and its
            // worker client read: the engine stops at it between tokens, and the
            // client's exchange watchdog is sized to it, so a generation that runs
            // to the output cap ends inside the deadline.
            let carried = FactWorkBudget(maximumInputTokens: budget.maximumInputTokens, maximumChunks: budget.maximumChunks,
                                         maximumFacts: budget.maximumFacts,
                                         deadlineUnixMilliseconds: UnixMilliseconds.from(deadline))
            let input = try JSONEncoder().encode(RuntimeFactPrompt(prompt: prompt, budget: carried))
            let output = try await manager.generate(request: .init(requestID: UUID(),
                renderedInput: input, maximumOutputTokens: descriptor.outputLimit, deadline: deadline),
                session: session)
            // An envelope that does not decode is a malformed worker response, as Rust's
            // `generate_prompt` maps it, never a bare decoding error.
            guard let raw = try? JSONDecoder().decode(RuntimeFactPromptOutput.self, from: output.bytes).rawOutput else {
                throw FactExtractionError.malformedResponse("native worker returned an undecodable raw output envelope")
            }
            await manager.release(reservation: lease)
            return raw
        } catch {
            await manager.release(reservation: lease)
            if let failure = error as? RuntimeFailure { throw Self.mapError(failure) }
            throw error
        }
    }

    public func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        let deadline = Date().addingTimeInterval(Self.defaultDeadlineSeconds(outputLimit: descriptor.outputLimit))
        let lease = try await admit(deadline: deadline)
        do {
            let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
            let payload = try JSONEncoder().encode(request)
            let generation = try await manager.generate(request: .init(requestID: UUID(),
                renderedInput: payload, maximumOutputTokens: descriptor.outputLimit, deadline: deadline),
                session: session)
            let response = try JSONDecoder().decode(FactExtractionResponse.self, from: generation.bytes)
            guard response.sourceDigest == request.sourceDigest,
                  response.providerID == spec.providerID,
                  response.modelID == spec.modelID,
                  response.modelVersion == spec.modelVersion,
                  response.schemaVersion == spec.schemaVersion else {
                throw FactExtractionError.malformedResponse("runtime response identity differs from request or recipe")
            }
            await manager.release(reservation: lease)
            return response
        } catch {
            await manager.release(reservation: lease)
            if let failure = error as? RuntimeFailure { throw Self.mapError(failure) }
            throw error
        }
    }

    /// Registers the package and reserves one request. Every RuntimeFailure
    /// from register or reserve is mapped as `mapError` says: a request the
    /// process budget cannot admit is resourceDenied at reserve, so unavailable.
    /// No lease is held on a throw.
    private func admit(deadline: Date) async throws -> RuntimeReservation {
        do {
            try await manager.register(descriptor: descriptor)
            return try await manager.reserve(request: .init(ownerID: ownerID,
                packageID: descriptor.packageID, priority: .background,
                requestBytes: requestBytes, deadline: deadline))
        } catch let failure as RuntimeFailure {
            throw Self.mapError(failure)
        }
    }
}
