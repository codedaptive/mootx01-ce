import Foundation
import CorpusKitProviders
import FactExtractionKit
import ModelRuntimeKit

/// Metadata/tokenization wrapper; model residency belongs to the process manager.
public struct RuntimeArcticFactSelector: FactSpanListSelector {
    private let manager: ModelRuntimeManager
    private let descriptor: ModelPackageDescriptor
    private let manifest: ArcticSelectorManifest
    private let tokenizer: WordPieceTokenizer
    public init(directory: URL, descriptor: ModelPackageDescriptor, manager: ModelRuntimeManager) throws {
        manifest = try ArcticSelectorManifest(directory: directory)
        tokenizer = try WordPieceTokenizer(contentsOf: directory.appendingPathComponent("vocab.txt"),
            vocabID: manifest.templateSHA256, maxTokens: Int.max)
        self.descriptor = descriptor; self.manager = manager
    }
    /// Splits `text` with the selector's own vocabulary; see `splitSource`.
    public func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
        try Self.splitSource(text: text, maximumContentTokens: maximumContentTokens, tokenizer: tokenizer)
    }

    /// The span rule `splitSource` implements: the model lab's reference implementation in
    /// `shared/common/spans.py` `SPAN_RULE_VERSION` and the shared vector's `rule`. Both selected-Tiny
    /// recipes carry it, so completions made under another split re-extract.
    /// The Rust twin is `arctic_selector::SPAN_RULE_VERSION`.
    public static let spanRuleVersion = "arctic-span-split-v2"

    /// The split's content-token ceiling, which bounds a finder package's `span_budget` (2046 content
    /// tokens plus [CLS] and [SEP] fill a 2048 graph). A span still runs on the smallest member graph
    /// that fits (`ArcticGraphForm.graphLength`).
    static let maximumSpanBudget = 2046

    public func find(text: String) async throws -> [FactTemplateFinding] {
        guard tokenizer.tokenize(text).count <= 512 else { throw FactExtractionError.invalidRequest("selector source exceeds 512 tokens") }
        let deadline = Date().addingTimeInterval(60)
        let lease: RuntimeReservation
        do {
            try await manager.register(descriptor: descriptor)
            lease = try await manager.reserve(request: .init(ownerID: UUID().uuidString,
                packageID: descriptor.packageID, priority: .background, requestBytes: Int64(text.utf8.count), deadline: deadline))
        } catch let failure as RuntimeFailure {
            throw Self.mapFailure(failure)
        }
        do {
            let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
            let labels = manifest.routingLabels, id = UUID()
            let response = try await manager.classify(request: .init(requestID: id, text: text, labels: labels,
                multiLabel: true, taskRecipe: "arctic-template-selector-v1", limit: labels.count, deadline: deadline), session: session)
            guard !response.truncated, response.coveredLabels == labels.count, response.requestID == id,
                  response.scores.map(\.labelID) == labels.map(\.id) else { throw FactExtractionError.inferenceFailed("incomplete selector output") }
            var categories: [String: Double] = [:], variants: [String: [String: Double]] = [:]
            for score in response.scores {
                let parts = score.labelID.split(separator: "/", maxSplits: 1).map(String.init)
                guard parts.count == 2, score.value.isFinite, (0...1).contains(score.value) else { throw FactExtractionError.inferenceFailed("invalid selector probability") }
                if parts[0] == "categories" { categories[parts[1]] = score.value }
                else { variants[String(parts[0].dropFirst("variant__".count)), default: [:]][parts[1]] = score.value }
            }
            await manager.release(reservation: lease)
            return try ArcticSelectorManifest.findings(categories: categories, variants: variants,
                threshold: manifest.threshold ?? 0.5, topK: manifest.topK)
        } catch let failure as RuntimeFailure {
            await manager.release(reservation: lease); throw Self.mapFailure(failure)
        } catch { await manager.release(reservation: lease); throw error }
    }
}
