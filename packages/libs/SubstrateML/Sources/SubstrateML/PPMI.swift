import Foundation

public struct DirectedPairCount: Sendable, Equatable {
    public let sourceTermID: String
    public let contextTermID: String
    public let count: UInt64
    public init(sourceTermID: String, contextTermID: String, count: UInt64) {
        self.sourceTermID = sourceTermID; self.contextTermID = contextTermID; self.count = count
    }
}

public struct PPMIRequest: Sendable {
    public let counts: [DirectedPairCount]
    public let keep: Int
    public let alpha: Double
    public let workLimit: Int
    public init(counts: [DirectedPairCount], keep: Int = 32, alpha: Double = 0.75,
                workLimit: Int = 1_000_000) {
        self.counts = counts; self.keep = keep; self.alpha = alpha; self.workLimit = workLimit
    }
}

public struct PPMINeighbour: Sendable, Equatable {
    public let termID: String
    public let score: Double
    public init(termID: String, score: Double) { self.termID = termID; self.score = score }
}

public struct PPMIResult: Sendable {
    public let neighbours: [String: [PPMINeighbour]]
    public let completed: Bool
    public let consumedWork: Int
    public let reason: String?
}

public enum PPMIError: Error, Sendable {
    case invalidRequest
    case inconsistentPair
    case countOverflow
    case nonFinite
}

public enum PPMI {
    /// Directed co-occurrence marginals, smoothed context prior and sparse
    /// top-N selection. No vocabulary-squared allocation is made.
    public static func neighbours(request: PPMIRequest) throws -> PPMIResult {
        guard (1...32).contains(request.keep), request.alpha.isFinite,
              request.alpha > 0, request.alpha <= 1, request.workLimit >= 0 else {
            throw PPMIError.invalidRequest
        }
        var pairs: [String: [String: UInt64]] = [:]
        for item in request.counts {
            guard !item.sourceTermID.isEmpty, !item.contextTermID.isEmpty else {
                throw PPMIError.invalidRequest
            }
            if let old = pairs[item.sourceTermID]?[item.contextTermID], old != item.count {
                throw PPMIError.inconsistentPair
            }
            pairs[item.sourceTermID, default: [:]][item.contextTermID] = item.count
        }
        var count = 0
        for contexts in pairs.values {
            let (next, overflow) = count.addingReportingOverflow(contexts.count)
            guard !overflow else { throw PPMIError.countOverflow }
            count = next
        }
        guard count <= request.workLimit / 2 else {
            return PPMIResult(neighbours: [:], completed: false,
                              consumedWork: request.workLimit, reason: "workLimit")
        }
        if count == 0 {
            return PPMIResult(neighbours: [:], completed: true, consumedWork: 0, reason: nil)
        }
        var rows: [String: UInt64] = [:]
        var columns: [String: UInt64] = [:]
        for source in pairs.keys.sorted() {
            for context in pairs[source]!.keys.sorted() {
                let value = pairs[source]![context]!
                let (row, rowOverflow) = rows[source, default: 0].addingReportingOverflow(value)
                let (column, columnOverflow) = columns[context, default: 0].addingReportingOverflow(value)
                guard !rowOverflow, !columnOverflow else { throw PPMIError.countOverflow }
                rows[source] = row; columns[context] = column
            }
        }
        let z = columns.keys.sorted().reduce(0.0) {
            $0 + pow(Double(columns[$1]!), request.alpha)
        }
        guard z.isFinite else { throw PPMIError.nonFinite }
        var result: [String: [PPMINeighbour]] = [:]
        for source in pairs.keys.sorted() {
            guard let row = rows[source], row > 0 else { continue }
            var selected: [PPMINeighbour] = []
            for context in pairs[source]!.keys.sorted() {
                let observed = pairs[source]![context]!
                guard observed > 0, let column = columns[context], column > 0, z > 0 else { continue }
                let score = max(0, log2(Double(observed)) + log2(z)
                    - log2(Double(row)) - request.alpha * log2(Double(column)))
                guard score.isFinite else { throw PPMIError.nonFinite }
                if score > 0 { selected.append(PPMINeighbour(termID: context, score: score)) }
            }
            selected.sort {
                if $0.score != $1.score { return $0.score > $1.score }
                return $0.termID < $1.termID
            }
            if !selected.isEmpty { result[source] = Array(selected.prefix(request.keep)) }
        }
        return PPMIResult(neighbours: result, completed: true,
                          consumedWork: count * 2, reason: nil)
    }

    /// Millibit payload: half away from zero, saturated at signed Int16 max.
    public static func encode(score: Double) throws -> Int16 {
        guard score.isFinite, score >= 0 else { throw PPMIError.nonFinite }
        return Int16(min(32_767, (score * 1_000).rounded(.toNearestOrAwayFromZero)))
    }
}
