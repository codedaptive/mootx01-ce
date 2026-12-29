import ModelRuntimeKit

public enum ResidentPlacementRecordCheck {
    public static let bundleVariable = "MOOT_LORA_EXPECT_BUNDLE_ID"
    public static let osBuildVariable = "MOOT_LORA_EXPECT_OS_BUILD"
    public static let mainHashVariable = "MOOT_LORA_EXPECT_MAIN_HASH"
    public static let unit = ModelComputeUnit.neuralEngine

    public enum Refusal: Equatable, Sendable, CustomStringConvertible {
        case unsetVariable(String)
        case mismatch(field: String, expected: String, actual: String?)
        case placement(requested: ModelComputeUnit?, actual: ModelComputeUnit?)

        public var description: String {
            switch self {
            case let .unsetVariable(variable):
                return "\(variable) unset: required before prefill"
            case let .mismatch(field, expected, actual):
                return "\(field) \(actual ?? "nil"): expected \(expected); refused before prefill"
            case let .placement(requested, actual):
                return "placement requested \(requested?.rawValue ?? "none"), loaded on \(actual?.rawValue ?? "none"): "
                    + "expected \(ResidentPlacementRecordCheck.unit.rawValue) for both; refused before prefill"
            }
        }
    }

    public static func refusals(
        environment: [String: String],
        bundleIdentifier: String?,
        osBuild: String,
        mainHash: String?,
        placement: ModelPlacement?
    ) -> [Refusal] {
        var results: [Refusal] = []
        let fields: [(String, String, String?)] = [
            (bundleVariable, "bundle id", bundleIdentifier),
            (osBuildVariable, "os build", osBuild),
            (mainHashVariable, "main.hash", mainHash)
        ]
        for (variable, field, actual) in fields {
            guard let expected = environment[variable], !expected.isEmpty else {
                results.append(.unsetVariable(variable))
                continue
            }
            if actual != expected {
                results.append(.mismatch(field: field, expected: expected, actual: actual))
            }
        }
        if placement?.requestedUnit != unit || placement?.unit != unit {
            results.append(.placement(requested: placement?.requestedUnit, actual: placement?.unit))
        }
        return results
    }
}
