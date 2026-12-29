extension GeniusLocusKit {
    #if DEBUG
    @TaskLocal static var factsBackfillPageSize: Int = 2_000
    #else
    static let factsBackfillPageSize = 2_000
    #endif
}
