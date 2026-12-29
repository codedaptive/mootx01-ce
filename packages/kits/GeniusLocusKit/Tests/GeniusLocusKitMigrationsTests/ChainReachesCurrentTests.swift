import Testing
import GeniusLocusKit
@testable import GeniusLocusKitSchemaMigrations

private let beforeCurrent = EstateFormatVersion(
    major: EstateFormatVersion.current.major,
    minor: EstateFormatVersion.current.minor - 1
)

@Suite struct ChainReachesCurrentTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let floor: EstateFormatVersion?
        let compiledHops: Set<EstateFormatVersion>
        let expected: Bool

        var testDescription: String { name }
    }

    @Test(arguments: [
        Row(name: "full set from 1.0", floor: .v1_0,
            compiledHops: [.v1_0, .v1_4, .v1_5, .v1_6, .v1_7, .v1_8, .v1_9, .v1_10, .v1_11,
                           .v1_12, .v1_13, .v1_14, .v1_15, .v1_16, .v1_17, .v1_18],
            expected: true),
        Row(name: "nil floor", floor: nil,
            compiledHops: [.v1_0, .v1_4, .v1_5, .v1_6, .v1_7, .v1_8, .v1_9, .v1_10, .v1_11,
                           .v1_12, .v1_13, .v1_14, .v1_15, .v1_16, .v1_17, .v1_18],
            expected: false),
        Row(name: "gapped first and last hop from 1.0", floor: .v1_0,
            compiledHops: [.v1_0, .v1_18],
            expected: false),
        Row(name: "1.0 missing only the last hop", floor: .v1_0,
            compiledHops: [.v1_0, .v1_4, .v1_5, .v1_6, .v1_7, .v1_8, .v1_9, .v1_10, .v1_11,
                           .v1_12, .v1_13, .v1_14, .v1_15, .v1_16, .v1_17],
            expected: false),
        Row(name: "1.1 needs 1.4 upward", floor: .v1_1,
            compiledHops: [.v1_4, .v1_5, .v1_6, .v1_7, .v1_8, .v1_9, .v1_10, .v1_11,
                           .v1_12, .v1_13, .v1_14, .v1_15, .v1_16, .v1_17, .v1_18],
            expected: true),
        Row(name: "1.11 with 1.11 to 1.18", floor: .v1_11,
            compiledHops: [.v1_11, .v1_12, .v1_13, .v1_14, .v1_15, .v1_16, .v1_17, .v1_18],
            expected: true),
        Row(name: "1.11 missing its own hop", floor: .v1_11,
            compiledHops: [.v1_12, .v1_13, .v1_14, .v1_15, .v1_16, .v1_17, .v1_18],
            expected: false),
        Row(name: "1.11 missing the last hop", floor: .v1_11,
            compiledHops: [.v1_11, .v1_12, .v1_13, .v1_14, .v1_15, .v1_16, .v1_17],
            expected: false),
        Row(name: "1.11 with an extra hop below the floor", floor: .v1_11,
            compiledHops: [.v1_0, .v1_11, .v1_12, .v1_13, .v1_14, .v1_15, .v1_16, .v1_17, .v1_18],
            expected: true),
        Row(name: "floor one below CURRENT with no hops", floor: beforeCurrent,
            compiledHops: [], expected: false),
        Row(name: "floor one below CURRENT with its hop", floor: beforeCurrent,
            compiledHops: [beforeCurrent], expected: true),
    ])
    func chainReachesCurrentAnswersEveryHopSet(_ row: Row) {
        #expect(GLKMigrationCatalog.chainReachesCurrent(floor: row.floor, compiledHops: row.compiledHops)
                == row.expected)
    }
}
