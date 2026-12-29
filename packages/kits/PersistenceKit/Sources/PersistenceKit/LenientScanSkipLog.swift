package struct LenientScanSkipLog: Sendable {
    private struct Failure: Equatable, Sendable {
        let column: String
        let failure: String
    }

    private let table: String
    private let sink: LenientScanSkipSink
    private var skipped = 0
    private var failures: [Failure] = []
    private var firstOutOfRangeTimestamp: String?

    package init(table: String, sink: @escaping LenientScanSkipSink) {
        self.table = table
        self.sink = sink
    }

    package mutating func record(column: String, failure: String, outOfRangeTimestamp: String?) {
        skipped += 1
        let entry = Failure(column: column, failure: failure)
        if !failures.contains(entry) { failures.append(entry) }
        if firstOutOfRangeTimestamp == nil { firstOutOfRangeTimestamp = outOfRangeTimestamp }
    }

    package var summary: String? {
        guard skipped > 0 else { return nil }
        let pairs = failures.map { "column '\($0.column)': \($0.failure)" }.joined(separator: "; ")
        let line = "lenient scan skipped \(skipped) row(s) in table '\(table)': \(pairs)"
        guard let firstOutOfRangeTimestamp else { return line }
        return line + "; first out-of-range timestamp: \(firstOutOfRangeTimestamp)"
    }

    package func emit() {
        if let summary { sink(summary) }
    }
}
