enum DutyBatchStep: Sendable {
    case spanEncodeBatch
    case spanDebt
    case centroidRebuild
    case factsBackfill
    case roomTopics
    case latticeBatch
    case wingLexicon
    case retrainBasis
    case rootRebuild
    case debtCount(DutyKind)
    case centroidDebt
    case upgradeDebt
    case roomTopicDebt
    case latticeDebt
    case latticeUpgradeDebt
    case wingLexiconDebt
    case retrainDebt
    case rootRebuildDebt
    case pendingCount(DutyKind)
    case payload(DutyKind)
    case send(DutyKind)
    case drain(DutyKind)

    var kind: DutyKind {
        switch self {
        case .spanEncodeBatch, .spanDebt, .centroidRebuild, .centroidDebt: .spanEncode
        case .factsBackfill: .factsBackfill
        case .roomTopics, .roomTopicDebt: .roomTopics
        case .latticeBatch, .latticeDebt, .latticeUpgradeDebt: .latticeScore
        case .wingLexicon, .wingLexiconDebt: .wingLexicon
        case .retrainBasis, .retrainDebt: .retrainBasis
        case .upgradeDebt: .factExtraction
        case .rootRebuild, .rootRebuildDebt: .rootRebuild
        case .debtCount(let kind), .pendingCount(let kind), .payload(let kind), .send(let kind), .drain(let kind):
            kind
        }
    }

    var label: String? {
        switch self {
        case .spanEncodeBatch, .factsBackfill, .retrainBasis, .rootRebuild: nil
        case .spanDebt: "span debt"
        case .centroidRebuild: "centroid rebuild"
        case .roomTopics: "room topics"
        case .latticeBatch: "lattice batch"
        case .wingLexicon: "wing lexicon"
        case .debtCount: "debt count"
        case .centroidDebt: "centroid debt"
        case .upgradeDebt: "upgrade debt"
        case .roomTopicDebt: "room topic debt"
        case .latticeDebt: "lattice debt"
        case .latticeUpgradeDebt: "lattice upgrade debt"
        case .wingLexiconDebt: "wing lexicon debt"
        case .retrainDebt: "retrain debt"
        case .rootRebuildDebt: "root rebuild debt"
        case .pendingCount: "pending count"
        case .payload: "payload"
        case .send: "send"
        case .drain: "drain"
        }
    }

    func failure(_ error: any Error) -> any Error {
        if error is CancellationError { return error }
        if case GeniusLocusKitError.estateNotOpen = error { return error }
        let detail = String(describing: error)
        let reason = label.map { "duty \(kind.rawValue): \($0): \(detail)" } ?? "duty \(kind.rawValue): \(detail)"
        return GeniusLocusKitError.underlyingEstateFailure(reason: reason)
    }

    /// Runs `body`; an error it throws is rethrown as `failure(error)`.
    /// `isolation` lets an actor caller pass a closure isolated to itself.
    func run<T>(isolation: isolated (any Actor)? = #isolation, _ body: () async throws -> T) async throws -> T {
        do {
            return try await body()
        } catch {
            throw failure(error)
        }
    }
}
