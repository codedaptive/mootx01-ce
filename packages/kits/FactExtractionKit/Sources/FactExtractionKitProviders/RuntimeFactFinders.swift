import CorpusKitProviders
import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The finder router as the product's `FactTemplateSelector` (contract C16
/// v3). Splitting is the Arctic span split over the package's `vocab.txt`.
/// Each seed member is one pass: it scores every span of the record
/// (GLiClass with one prompt over the finder's label texts in canonical
/// order, the span `<<`-rewritten as `rewrite` says; Arctic over its
/// categories head), returning calibrated probabilities (each member's
/// temperature from its manifest). The route then takes, per finder, each
/// variant's seed mean per span, the record's score bytes
/// (`FactFinderRouter.recordBytes`) and the router's send list
/// (`FactFinderRouter.route`, the package's threshold mode and ceiling); each
/// sent template is one entry on the trusted variant's best span, its
/// confidence that span's trusted probability. The fact finder's entries
/// come first, then the factoid finder's.
public struct RuntimeFactFinders: FactTemplateSelector {
    /// One member classification: the seed member's directory name, its kind
    /// and the request, answered by that member's runtime.
    public typealias Classify = @Sendable (_ member: String, _ kind: FactFinderMember,
                                           _ request: ClassificationRequest) async throws -> RuntimeClassification
    public let package: FactFinderPackage
    /// The loaded package's content-token budget for splitting sources.
    public var spanBudget: Int { package.spanBudget }
    let members: [FactFinderPackage.Member]
    private let tokenizer: WordPieceTokenizer
    private let classify: Classify

    /// Finders over `package` whose classifications go through `classify`.
    public init(package: FactFinderPackage, classify: @escaping Classify) throws {
        self.package = package
        members = package.members
        tokenizer = try WordPieceTokenizer(contentsOf: package.directory.appendingPathComponent("vocab.txt"),
            vocabID: "kgf-finders-split:" + package.vocabSHA256, maxTokens: Int.max)
        self.classify = classify
    }

    /// Finders whose member residency belongs to `manager`: each member
    /// classification registers that member's descriptor, leases it for one
    /// request and releases it. `descriptors` maps a seed member's directory
    /// name → its descriptor.
    public init(package: FactFinderPackage, descriptors: [String: ModelPackageDescriptor],
                manager: ModelRuntimeManager) throws {
        try self.init(package: package) { member, _, request in
            guard let descriptor = descriptors[member] else { throw FactExtractionError.unavailable("finder member not installed") }
            try await manager.register(descriptor: descriptor)
            let lease = try await manager.reserve(request: .init(ownerID: UUID().uuidString,
                packageID: descriptor.packageID, priority: .background,
                requestBytes: Int64(request.text.utf8.count), deadline: request.deadline))
            do {
                let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
                let response = try await manager.classify(request: request, session: session)
                await manager.release(reservation: lease)
                return response
            } catch { await manager.release(reservation: lease); throw error }
        }
    }

    /// The Arctic span split over the package vocabulary.
    public func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
        try RuntimeArcticFactSelector.splitSource(text: text, maximumContentTokens: maximumContentTokens, tokenizer: tokenizer)
    }

    /// The GLiClass members were trained on text with every `<<` written
    /// `< <`, so the span is rewritten the same way before their prompt is
    /// built: left to right over Unicode scalars, non-overlapping (Python
    /// `str.replace`), `<<<` becoming `< <<`. The prompt markers `<<LABEL>>`
    /// and `<<SEP>>` therefore never reach the runtime from source text. The
    /// Arctic members read the span as written.
    public static func rewrite(_ text: String) -> String {
        let scalars = Array(text.unicodeScalars)
        var output = String.UnicodeScalarView()
        var index = 0
        while index < scalars.count {
            if scalars[index] == "<", index + 1 < scalars.count, scalars[index + 1] == "<" {
                output.append(contentsOf: "< <".unicodeScalars); index += 2
            } else { output.append(scalars[index]); index += 1 }
        }
        return String(output)
    }

    /// One pass per seed member (`FactFinderPackage.members`).
    public var findPasses: Int { members.count }

    public func findPass(_ pass: Int, spans: [String]) async throws -> FactSelectorPass {
        guard members.indices.contains(pass) else { throw FactExtractionError.invalidRequest("selector pass contract mismatch") }
        let member = members[pass]
        var values: [[String: Double]] = []
        for span in spans {
            if let arctic = member.seed.arctic {
                values.append(try await probabilities(member: member, text: span, labels: arctic.routingLabels, templates: arctic.labels))
            } else {
                values.append(try await probabilities(member: member, text: Self.rewrite(span),
                    labels: member.finder.gliclassLabels, templates: member.finder.labels))
            }
        }
        return .probabilities(values)
    }

    private func probabilities(member: FactFinderPackage.Member, text: String,
                               labels: [RuntimeLabel], templates: [String]) async throws -> [String: Double] {
        let id = UUID()
        let request = ClassificationRequest(requestID: id, text: text, labels: labels, multiLabel: true,
            taskRecipe: FactFinderPackage.architectureName, limit: labels.count, deadline: Date().addingTimeInterval(60))
        let response: RuntimeClassification
        do { response = try await classify(member.seed.name, member.variant.kind, request) }
        catch RuntimeFailure.reservedMarker { throw FactExtractionError.invalidRequest("selector span holds a reserved GLiClass marker") }
        catch RuntimeFailure.requestLimitExceeded { throw FactExtractionError.needsSubdivision("finder member input exceeds its largest sequence length") }
        catch let failure as RuntimeFailure { throw FactExtractionError.unavailable("finder member: \(failure)") }
        guard !response.truncated, response.coveredLabels == labels.count, response.requestID == id,
              response.scores.map(\.labelID) == labels.map(\.id) else { throw FactExtractionError.inferenceFailed("incomplete finder output") }
        var values: [String: Double] = [:]
        for (score, template) in zip(response.scores, templates) {
            guard score.value.isFinite, (0...1).contains(score.value) else { throw FactExtractionError.inferenceFailed("invalid finder probability") }
            values[template] = score.value
        }
        return values
    }
}
