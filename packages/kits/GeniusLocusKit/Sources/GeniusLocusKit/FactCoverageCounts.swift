import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit

/// Internal rather than private so `ReceivedTextComparisonTests` can reach the exclusion parse.
struct FactCoverageCounts {
    var eligible = 0, facts = 0, empty = 0, negative = 0, partial = 0
    var rejected = 0, failed = 0, unsupported = 0, deferred = 0, legacy = 0
    var value: FactCoverage {
        FactCoverage(eligibleSources: eligible, completedWithFacts: facts, completedEmpty: empty,
            filteredNegative: negative, partial: partial, rejected: rejected, failed: failed,
            unsupported: unsupported, deferred: deferred, legacyUnknown: legacy,
            complete: eligible == facts + empty + negative)
    }
    /// Whether every exclusion and template selection `result` cites is the
    /// decision the current qualifier would make. `currentBase` is the current
    /// whole-source qualification work key, nil when no qualifier is filtering.
    /// - A whole clause is current when its digest is `currentBase`'s.
    /// - A scoped clause is current when its digest is the scoped work key
    ///   derived from `currentBase`, its shapes and its one range.
    /// - A clause whose shapes the query does not ask for does not matter.
    /// - Every selection must be the base key under that selection's
    ///   `templateSelectionPolicyRevision`: routing under another qualifier is
    ///   stale whatever shapes the query asks for.
    /// The reason is parsed on bytes (`ExclusionReason`): it may have come
    /// from another device.
    static func exclusionsCurrent(_ result: DerivationResult, shapes: Set<String>, currentBase: WorkKey?) -> Bool {
        guard let reason = result.coverage.reason else { return true }
        guard let (clauses, selections) = ExclusionReason.parse(reason)?.parts else { return false }
        func names(_ digest: String, _ work: WorkKey?) -> Bool {
            guard let work, let named = try? work.digest() else { return false }
            return ReceivedText.equal(named, digest)
        }
        // Clause shape ids are ASCII by the grammar, so `Set<String>` membership is byte membership.
        for clause in clauses {
            guard clause.shapes.allSatisfy({ FactExtractionKit.FactShapeCatalog.shape(id: $0) != nil }) else { return false }
            guard clause.shapes.contains(where: shapes.contains) else { continue }
            let expected: WorkKey?
            switch clause.scope {
            case nil: expected = currentBase
            case let scope? where scope.count == 1:
                expected = currentBase.map { FactQualificationDerivation.scopedWorkKey($0, shapes: clause.shapes, scope: scope[0]) }
            default: expected = nil
            }
            guard names(clause.digest, expected) else { return false }
        }
        return selections.allSatisfy { digest, coverage in
            names(digest, currentBase.flatMap { base in
                coverage.templateSelectionPolicyRevision(basePolicy: base.targetPolicyRevision).map {
                    WorkKey(sourceRevision: base.sourceRevision, taskID: base.taskID, semanticRecipeID: base.semanticRecipeID,
                            catalogID: base.catalogID, targetPolicyRevision: $0)
                }
            })
        }
    }
    static func covers(_ result: DerivationResult, source: Drawer, shapes: Set<String>) -> Bool {
        result.coverage.complete && shapes.isSubset(of: Set(result.coverage.requestedShapeIDs))
            && result.coverage.validates(sourceUTF8ByteCount: source.content.utf8.count, outcome: result.outcome)
    }
}
