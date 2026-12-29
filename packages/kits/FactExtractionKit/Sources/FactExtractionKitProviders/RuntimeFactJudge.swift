import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// A judge whose scores run through `manager`: each score registers the
/// descriptor, leases it for one request, scores and releases, as a finder
/// member's classification does. A runtime refusal (no memory now, a deadline)
/// is `FactExtractionError.unavailable`, so the source waits rather than
/// failing; any other runtime failure is `inferenceFailed`.
public struct RuntimeFactJudge: FactJudge {
    public let descriptor: ModelPackageDescriptor
    private let manager: ModelRuntimeManager

    public init(descriptor: ModelPackageDescriptor, manager: ModelRuntimeManager) {
        self.descriptor = descriptor; self.manager = manager
    }

    /// The judge model's confidence that `candidate` from `spanText` is true,
    /// through the runtime.
    public func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double {
        let payload = FactJudgeRuntime.Payload(template: candidate.template, variant: candidate.variant,
                                               fields: candidate.fields, spanText: spanText)
        let encoder = JSONEncoder(); encoder.outputFormatting = [.sortedKeys]
        let text = String(decoding: try encoder.encode(payload), as: UTF8.self)
        let id = UUID()
        let request = ClassificationRequest(requestID: id, text: text, labels: [FactJudgeRuntime.trueLabel],
            multiLabel: true, taskRecipe: FactJudgeRuntime.taskRecipe, limit: 1,
            deadline: Date().addingTimeInterval(FactJudgeRuntime.scoreSeconds))
        let response: RuntimeClassification
        do {
            try await manager.register(descriptor: descriptor)
            let lease = try await manager.reserve(request: .init(ownerID: UUID().uuidString,
                packageID: descriptor.packageID, priority: .background,
                requestBytes: Int64(text.utf8.count), deadline: request.deadline))
            do {
                let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
                response = try await manager.classify(request: request, session: session)
                await manager.release(reservation: lease)
            } catch { await manager.release(reservation: lease); throw error }
        } catch let failure as RuntimeFailure {
            switch failure {
            case .resourceDenied, .deadlineExceeded, .cancelled, .unavailableBackend:
                throw FactExtractionError.unavailable("judge model: \(failure)")
            default:
                throw FactExtractionError.inferenceFailed("judge model: \(failure)")
            }
        }
        guard response.requestID == id, response.scores.map(\.labelID) == [FactJudgeRuntime.trueLabel.id] else {
            throw FactExtractionError.inferenceFailed("judge model: incomplete output")
        }
        return response.scores[0].value
    }

    /// The on-device verdict: `score`'s confidence. The source's access
    /// posture is not consulted, because nothing leaves the device.
    public func judge(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment {
        .local(confidence: try await score(candidate, spanText: spanText))
    }

    /// Unloads the judge's backend if it is idle (`unloadIfIdle`), so the
    /// next batch's finders and Tiny find room without unloading each other.
    public func releaseModel() async {
        await manager.unloadIfIdle(packageID: descriptor.packageID)
    }
}
