public struct ConformanceReport: Sendable, Equatable {
    public let casesRun: Int
    public let differing: [ConformanceDifference]

    public init(casesRun: Int, differing: [ConformanceDifference]) {
        self.casesRun = casesRun
        self.differing = differing
    }
}
