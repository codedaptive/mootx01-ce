// FDCSemanticRanker+HierarchyDecision.swift
//
// The confidence-gated hierarchy decision over ranked candidates
// (FDCSemanticRanker.swift).

import Foundation

extension FDCSemanticRanker {
    private static let aggregateCandidateLimit = 5
    private static let minimumMatchedFeatures = 8

    /// Convert noisy code-level rankings into conservative hierarchy evidence.
    /// Main classes are selected from the five strongest candidates per class.
    /// A single candidate may select its class only when it dominates the next
    /// candidate by 3:2. One further hierarchy level is allowed when multiple
    /// candidates agree on that subtree; final leaf precision remains the job
    /// of the source-owned evidence policy.
    public func hierarchyDecision(_ text: String, frame: FDCFrame) -> FDCSemanticDecision? {
        let candidates = rank(text, limit: metadata.codeCount)
        return hierarchyDecision(candidates, frame: frame)
    }

    func hierarchyDecision(
        _ candidates: [FDCSemanticCandidate],
        frame: FDCFrame
    ) -> FDCSemanticDecision? {
        guard let top = candidates.first,
              top.matchedFeatures >= Self.minimumMatchedFeatures else { return nil }

        let topMain = mainClass(for: top.code, frame: frame)
        let secondScore = candidates.dropFirst().first?.score ?? 0
        let dominantTop = ratioAtLeast(
            top.score, secondScore, numerator: 3, denominator: 2)

        let mainBuckets = aggregate(candidates) { mainClass(for: $0.code, frame: frame) }
        guard let aggregateWinner = mainBuckets.first else { return nil }
        let aggregateRunnerScore = mainBuckets.dropFirst().first?.score ?? 0

        let selectedMain: String
        let selectedScore: Int64
        let selectedRunnerScore: Int64
        if dominantTop {
            selectedMain = topMain
            selectedScore = top.score
            selectedRunnerScore = secondScore
        } else {
            guard ratioAtLeast(
                aggregateWinner.score,
                aggregateRunnerScore,
                numerator: 6,
                denominator: 5) else { return nil }
            selectedMain = aggregateWinner.key
            selectedScore = aggregateWinner.score
            selectedRunnerScore = aggregateRunnerScore
        }

        let selectedCandidates = candidates.filter {
            mainClass(for: $0.code, frame: frame) == selectedMain
        }
        let selectedTop = selectedCandidates.first ?? top
        var selectedCode = selectedMain

        let childBuckets = aggregate(selectedCandidates) { candidate in
            child(onPathTo: candidate.code, below: selectedMain, frame: frame)
        }
        if let childWinner = childBuckets.first, childWinner.count >= 2 {
            let childRunnerScore = childBuckets.dropFirst().first?.score ?? 0
            let ordinaryDominance = ratioAtLeast(
                childWinner.score, childRunnerScore, numerator: 4, denominator: 3)
            let strongDominance = ratioAtLeast(
                childWinner.score, childRunnerScore, numerator: 8, denominator: 5)
            let leadingChildren = selectedCandidates.prefix(2).compactMap {
                child(onPathTo: $0.code, below: selectedMain, frame: frame)
            }
            let leadingConsensus = leadingChildren.count == 2
                && leadingChildren.allSatisfy { $0 == childWinner.key }
            if ordinaryDominance && (leadingConsensus || strongDominance) {
                selectedCode = childWinner.key
            }
        }

        return FDCSemanticDecision(
            code: selectedCode,
            mainClass: selectedMain,
            score: selectedScore,
            runnerUpScore: selectedRunnerScore,
            matchedFeatures: selectedTop.matchedFeatures)
    }

    private struct AggregateBucket {
        let key: String
        let score: Int64
        let count: Int
    }

    private func aggregate(
        _ candidates: [FDCSemanticCandidate],
        key: (FDCSemanticCandidate) -> String?
    ) -> [AggregateBucket] {
        var scores: [String: [Int64]] = [:]
        for candidate in candidates {
            guard let bucket = key(candidate) else { continue }
            scores[bucket, default: []].append(candidate.score)
        }
        return scores.map { bucket, values in
            let strongest = values.sorted(by: >).prefix(Self.aggregateCandidateLimit)
            return AggregateBucket(
                key: bucket,
                score: strongest.reduce(0, +),
                count: values.count)
        }.sorted {
            if $0.score != $1.score { return $0.score > $1.score }
            return $0.key < $1.key
        }
    }

    private func mainClass(for code: String, frame: FDCFrame) -> String {
        if Self.isMainClass(code) { return code }
        return frame.ancestors(of: code).reversed().first(where: Self.isMainClass) ?? "000"
    }

    private func child(onPathTo code: String, below node: String, frame: FDCFrame) -> String? {
        let path = frame.ancestors(of: code) + [code]
        guard let index = path.firstIndex(of: node), index + 1 < path.count else { return nil }
        return path[index + 1]
    }

    private static func isMainClass(_ code: String) -> Bool {
        let bytes = Array(code.utf8)
        return bytes.count == 3
            && bytes.allSatisfy { $0 >= 48 && $0 <= 57 }
            && bytes[1] == 48 && bytes[2] == 48
    }

    private func ratioAtLeast(
        _ winner: Int64,
        _ runner: Int64,
        numerator: Int64,
        denominator: Int64
    ) -> Bool {
        guard winner > 0 else { return false }
        return runner == 0 || winner * denominator >= runner * numerator
    }
}
