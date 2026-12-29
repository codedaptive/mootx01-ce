// codechi:test zut
import FactExtractionKitTestSupport
import ModelRuntimeKit
import Testing

struct ResidentPlacementRecordCheckTests {
    typealias Refusal = ResidentPlacementRecordCheck.Refusal

    private static let bundleKey = "MOOT_LORA_EXPECT_BUNDLE_ID"
    private static let buildKey = "MOOT_LORA_EXPECT_OS_BUILD"
    private static let hashKey = "MOOT_LORA_EXPECT_MAIN_HASH"
    private static let bundle = "com.apple.dt.xctest.tool"
    private static let build = "26C60"
    private static let hash = "6aaf35012d33825d91fc91502f9f594a6016366bd2efda36c9b7af5c76246697"

    struct Row: Sendable, CustomTestStringConvertible {
        let testDescription: String
        var environment = [bundleKey: bundle, buildKey: build, hashKey: hash]
        var bundleIdentifier: String? = bundle
        var osBuild = build
        var mainHash: String? = hash
        var placement: ModelPlacement? = .init(model: "base.aimodel", requestedUnit: .neuralEngine,
                                               unit: .neuralEngine, fallbackReason: nil)
        let expected: [Refusal]
    }

    private static let rows: [Row] = [
        Row(testDescription: "all match", expected: []),
        Row(testDescription: "unset bundle", environment: [buildKey: build, hashKey: hash],
            expected: [.unsetVariable(bundleKey)]),
        Row(testDescription: "unset build", environment: [bundleKey: bundle, hashKey: hash],
            expected: [.unsetVariable(buildKey)]),
        Row(testDescription: "unset hash", environment: [bundleKey: bundle, buildKey: build],
            expected: [.unsetVariable(hashKey)]),
        Row(testDescription: "empty bundle", environment: [bundleKey: "", buildKey: build, hashKey: hash],
            expected: [.unsetVariable(bundleKey)]),
        Row(testDescription: "different bundle", bundleIdentifier: "other.tool",
            expected: [.mismatch(field: "bundle id", expected: bundle, actual: "other.tool")]),
        Row(testDescription: "different build", osBuild: "26C61",
            expected: [.mismatch(field: "os build", expected: build, actual: "26C61")]),
        Row(testDescription: "different hash", mainHash: "abcd",
            expected: [.mismatch(field: "main.hash", expected: hash, actual: "abcd")]),
        Row(testDescription: "missing hash", mainHash: nil,
            expected: [.mismatch(field: "main.hash", expected: hash, actual: nil)]),
        Row(testDescription: "missing bundle", bundleIdentifier: nil,
            expected: [.mismatch(field: "bundle id", expected: bundle, actual: nil)]),
        Row(testDescription: "GPU fallback", placement: .init(model: "base.aimodel", requestedUnit: .neuralEngine,
            unit: .gpu, fallbackReason: "unavailable"), expected: [.placement(requested: .neuralEngine, actual: .gpu)]),
        Row(testDescription: "GPU requested and loaded", placement: .init(model: "base.aimodel", requestedUnit: .gpu,
            unit: .gpu, fallbackReason: nil), expected: [.placement(requested: .gpu, actual: .gpu)]),
        Row(testDescription: "GPU requested only", placement: .init(model: "base.aimodel", requestedUnit: .gpu,
            unit: .neuralEngine, fallbackReason: nil), expected: [.placement(requested: .gpu, actual: .neuralEngine)]),
        Row(testDescription: "missing placement", placement: nil, expected: [.placement(requested: nil, actual: nil)]),
        Row(testDescription: "empty environment", environment: [:],
            expected: [.unsetVariable(bundleKey), .unsetVariable(buildKey), .unsetVariable(hashKey)])
    ]

    @Test(arguments: rows)
    func refusals(_ row: Row) {
        #expect(ResidentPlacementRecordCheck.refusals(
            environment: row.environment, bundleIdentifier: row.bundleIdentifier, osBuild: row.osBuild,
            mainHash: row.mainHash, placement: row.placement
        ) == row.expected)
    }

    @Test func descriptionTokens() {
        #expect(Refusal.unsetVariable(Self.buildKey).description.contains("MOOT_LORA_EXPECT_OS_BUILD"))
        let mismatch = Refusal.mismatch(field: "os build", expected: Self.build, actual: "26C61").description
        #expect(mismatch.contains("os build 26C61: expected \(Self.build)"))
    }
}
