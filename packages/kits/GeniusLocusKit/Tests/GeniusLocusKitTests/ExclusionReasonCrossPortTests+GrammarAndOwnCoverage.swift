// ExclusionReasonCrossPortTests+GrammarAndOwnCoverage.swift
// ExclusionReasonCrossPortTests: reason grammar fixture and this port's own coverage (suite declared in ExclusionReasonCrossPortTests.swift).

import FactExtractionKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

extension ExclusionReasonCrossPortTests {
    /// Every case parses as the fixture states, compared with every string as
    /// bytes, and a parsed v2 reason is written back byte for byte.
    @Test("every fixture reason parses as Rust parses it")
    func everyFixtureReasonParses() throws {
        struct File: Decodable { let cases: [ReasonCase] }
        let cases = try JSONDecoder().decode(File.self, from: Data(contentsOf: Self.fixtureURL("P14-exclusion-reasons.json"))).cases
        #expect(cases.count >= 20)
        for item in cases {
            let parsed = ExclusionReason.parse(item.reason)
            let expected: ExclusionReason.Parsed? = item.expected.map { expected in
                if let written = expected.exclusions { return .exclusions(Self.clauses(written)) }
                let routing = expected.routing!
                return .routing(exclusions: routing.exclusions.map(Self.clauses), selections: routing.selections)
            }
            switch (parsed, expected) {
            case (nil, nil): break
            case let (found?, wanted?): #expect(ReceivedText.equal(value: found, wanted), "\(item.name)")
            default: Issue.record("\(item.name): parsed \(String(describing: parsed)), expected \(String(describing: expected))")
            }
            if case let .exclusions(found)? = parsed, item.reason.utf8.starts(with: ExclusionReason.exclusionsV2.utf8) {
                #expect(ReceivedText.equal(ExclusionReason.formatExclusions(found), item.reason), "\(item.name)")
            }
        }
    }

    /// recorded) is written as a whole v2 clause, and this port's coverage
    /// check counts the result current against the base key it cites; a stored
    /// v1 reason with the same clause reads the same; another qualifier makes
    /// it not current.
    @Test("a result this port writes with exclusions counts as current in its own coverage")
    func ownResultIsCurrent() throws {
        let digest = try Self.base.digest()
        let progress = TypedFactProgress(coveredRanges: [SourceByteRange(start: 0, end: 10)],
            qualifiedExcludedShapes: [digest: ["work", "birthday"]])
        let written = try #require(progress.coverage.reason)
        #expect(ReceivedText.equal(written, "qualified-exclusions-v2:\(digest)=birthday,work"))
        let shapes: Set<String> = ["birthday", "work"]
        let changed = WorkKey(sourceRevision: Self.revision, taskID: Self.base.taskID, semanticRecipeID: Self.base.semanticRecipeID,
                              catalogID: Self.base.catalogID, targetPolicyRevision: "another-policy")
        for reason in [written, "qualified-exclusions-v1:\(digest)=birthday,work"] {
            let result = try Self.factResult(DerivationCoverage(requestedShapeIDs: progress.coverage.requestedShapeIDs,
                coveredRangesByShape: progress.coverage.coveredRangesByShape, complete: true, reason: reason))
            #expect(FactCoverageCounts.exclusionsCurrent(result, shapes: shapes, currentBase: Self.base), "\(reason)")
            #expect(!FactCoverageCounts.exclusionsCurrent(result, shapes: shapes, currentBase: changed), "\(reason)")
            #expect(!FactCoverageCounts.exclusionsCurrent(result, shapes: shapes, currentBase: nil), "\(reason)")
            // A query for shapes the clause does not exclude does not depend on it.
            #expect(FactCoverageCounts.exclusionsCurrent(result, shapes: ["location"], currentBase: nil), "\(reason)")
        }
    }

}
