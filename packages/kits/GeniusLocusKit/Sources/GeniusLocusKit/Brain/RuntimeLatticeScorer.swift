import Foundation
import LatticeLib
import ModelRuntimeKit

/// Filing recipe over the process-owned classifier. Fact qualification may
/// use the same descriptor and loaded engine, but uses another task recipe and
/// per-request labels. No model runs during activation or metadata inspection.
public struct RuntimeLatticeScorer: LatticeScorer {
    public let packageID: String
    public let providerRecipeID: String
    public let policyProfileID: String
    public let supportedLanguages: Set<String>
    public let labelLimit: Int
    public let inputLimit: Int
    private let taskRecipeID: String
    private let ownerID: String
    private let descriptor: ModelPackageDescriptor
    private let manager: ModelRuntimeManager

    public init(manager: ModelRuntimeManager, descriptor: ModelPackageDescriptor,
                providerRecipeID: String, taskRecipeID: String, policyProfileID: String,
                ownerID: String, labelLimit: Int = 14) {
        self.manager = manager; self.descriptor = descriptor
        self.packageID = descriptor.packageID; self.providerRecipeID = providerRecipeID
        self.taskRecipeID = taskRecipeID; self.policyProfileID = policyProfileID
        self.ownerID = ownerID; self.supportedLanguages = descriptor.languages
        self.labelLimit = min(14, max(1, labelLimit))
        self.inputLimit = descriptor.inputLimit
    }

    public func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult {
        guard descriptor.supportedTaskKinds.contains("classification"),
              request.catalog.language == "en", supportedLanguages.contains("en") else {
            return .init(sourceRevision: request.sourceRevision, packageID: packageID,
                providerRecipeID: providerRecipeID, catalogID: request.catalog.catalogID,
                policyProfileID: policyProfileID, scores: [],
                coverage: .init(requestedLabels: request.catalog.labels.count,
                    coveredLabelIDs: [], inputTruncated: false), disposition: .unsupported)
        }
        guard request.workBudget > 0, request.keep > 0, !request.catalog.labels.isEmpty else {
            throw RuntimeFailure.inferenceFailed
        }
        guard request.text.utf8.count <= inputLimit else {
            return .init(sourceRevision: request.sourceRevision, packageID: packageID,
                providerRecipeID: providerRecipeID, catalogID: request.catalog.catalogID,
                policyProfileID: policyProfileID, scores: [],
                coverage: .init(requestedLabels: request.catalog.labels.count,
                    coveredLabelIDs: [], inputTruncated: true), disposition: .partial)
        }
        try await manager.register(descriptor: descriptor)
        let deadline = Date().addingTimeInterval(60)
        let lease = try await manager.reserve(request: .init(ownerID: ownerID,
            packageID: packageID, priority: .background, requestBytes: 0, deadline: deadline))
        do {
            let session = try await manager.session(packageID: packageID, reservation: lease)
            var scores: [LatticeScore] = []
            var covered: [String] = []
            var truncated = false
            let batches = stride(from: 0, to: request.catalog.labels.count, by: labelLimit)
            for offset in batches.prefix((request.workBudget + labelLimit - 1) / labelLimit) {
                try Task.checkCancellation()
                let labels = Array(request.catalog.labels[offset..<min(offset + labelLimit,
                    request.workBudget, request.catalog.labels.count)])
                let requestID = UUID()
                let output = try await manager.classify(request: .init(requestID: requestID,
                    text: request.text, labels: labels.map { .init(id: $0.labelID, text: $0.descriptiveText) },
                    multiLabel: true, taskRecipe: taskRecipeID, limit: labels.count, deadline: deadline),
                    session: session)
                let expected = Set(labels.map(\.labelID))
                guard output.requestID == requestID, output.coveredLabels == labels.count,
                      output.scores.count == labels.count,
                      Set(output.scores.map(\.labelID)) == expected,
                      output.scores.allSatisfy({ $0.value.isFinite && (0...1).contains($0.value) }) else {
                    truncated = true; continue
                }
                truncated = truncated || output.truncated
                if output.truncated { continue }
                let byID = Dictionary(uniqueKeysWithValues: labels.map { ($0.labelID, $0.code) })
                covered.append(contentsOf: labels.map(\.labelID))
                scores.append(contentsOf: output.scores.map {
                    LatticeScore(code: byID[$0.labelID]!, rawScore: $0.value, scoreKind: .sigmoid)
                })
            }
            let result = LatticeScoreResult.validate(request: request, packageID: packageID,
                providerRecipeID: providerRecipeID, policyProfileID: policyProfileID,
                scores: scores, coveredLabelIDs: covered, inputTruncated: truncated)
            await manager.release(reservation: lease)
            return result
        } catch {
            await manager.release(reservation: lease)
            throw error
        }
    }
}
