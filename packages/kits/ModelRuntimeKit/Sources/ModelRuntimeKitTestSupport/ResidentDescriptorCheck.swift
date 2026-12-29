import Foundation

public enum ResidentDescriptorCheck {
    public struct Expected: Equatable, Sendable {
        public static let prefillTokenVariable = "MOOT_LORA_EXPECT_PREFILL_TOKEN_SHAPE"
        public static let extendTokenVariable = "MOOT_LORA_EXPECT_EXTEND_TOKEN_SHAPE"
        public static let cacheVariable = "MOOT_LORA_EXPECT_CACHE_SHAPE"
        public let prefillToken: [Int]?
        public let extendToken: [Int]?
        public let cache: [Int]?

        public init(prefillToken: [Int]? = nil, extendToken: [Int]? = nil, cache: [Int]? = nil) {
            self.prefillToken = prefillToken
            self.extendToken = extendToken
            self.cache = cache
        }

        public static func read(environment: [String: String]) throws -> Expected {
            func shape(_ variable: String) throws -> [Int]? {
                guard let value = environment[variable], !value.isEmpty else { return nil }
                let pieces = value.split(separator: ",")
                let error = MalformedShape(variable: variable, value: value)
                guard !pieces.isEmpty else { throw error }
                return try pieces.map { piece in
                    guard let dim = Int(piece.trimmingCharacters(in: .whitespacesAndNewlines)), dim >= 1 else {
                        throw error
                    }
                    return dim
                }
            }
            return try Expected(prefillToken: shape(prefillTokenVariable), extendToken: shape(extendTokenVariable),
                                cache: shape(cacheVariable))
        }

        fileprivate func tokenShape(step: String) -> [Int]? {
            switch step {
            case "prefill": prefillToken
            case "extend": extendToken
            default: nil
            }
        }
    }

    public struct MalformedShape: Error, Equatable {
        public let variable: String
        public let value: String
    }

    public enum Failure: Equatable, Sendable, CustomStringConvertible {
        case dynamicShape(step: String, tensor: String, shape: [Int])
        case cacheNotFloat16(step: String, tensor: String, scalarType: String)
        case cacheMismatch(step: String, tensor: String, expected: [Int], actual: [Int])
        case shapeMismatch(step: String, tensor: String, expected: [Int], actual: [Int])
        case missingStep(step: String)

        public var description: String {
            let source = "source aimodel export requirement"
            let layout = "MODELRUNTIMEKIT_INTERFACE resident step layout"
            switch self {
            case let .dynamicShape(step, tensor, shape):
                return "\(step) \(tensor) shape \(shape): measure static shape; "
                    + "threshold hasDynamicShape false and every dim >= 1; \(source) and \(layout)"
            case let .cacheNotFloat16(step, tensor, scalarType):
                return "\(step) \(tensor) scalar type \(scalarType): measure cache scalar type; "
                    + "threshold \(ResidentDescriptorCheck.float16); \(source) and \(layout)"
            case let .cacheMismatch(step, tensor, expected, actual):
                return "\(step) \(tensor) shape \(actual) differs from first cache_k \(expected): "
                    + "measure cache identity across functions; threshold equal to the first function's cache_k; "
                    + "source \(layout) and resident base load"
            case let .shapeMismatch(step, tensor, expected, actual):
                return "\(step) \(tensor) shape \(actual): measure exact shape; "
                    + "threshold \(expected) from the expected-shape variable; \(source)"
            case let .missingStep(step):
                return "\(step) function not loaded: measure extend token shape; "
                    + "threshold present when \(Expected.extendTokenVariable) is set; \(source)"
            }
        }
    }

    public static let float16 = "float16"

    public static func failures(_ evidence: ResidentDescriptorEvidence, expected: Expected) -> [Failure] {
        var results: [Failure] = []
        let firstCache = evidence.functions.first?.cacheK.shape
        for function in evidence.functions {
            let step = function.step
            func check(_ tensor: ResidentDescriptorEvidence.Tensor, role: String, target: [Int]?, cache: [Int]?) {
                let shape = tensor.shape
                if tensor.hasDynamicShape || shape.contains(where: { $0 < 1 }) {
                    results.append(.dynamicShape(step: step, tensor: role, shape: shape))
                }
                if let cache {
                    if tensor.scalarType != float16 {
                        results.append(.cacheNotFloat16(step: step, tensor: role, scalarType: tensor.scalarType))
                    }
                    if shape != cache {
                        results.append(.cacheMismatch(step: step, tensor: role, expected: cache, actual: shape))
                    }
                }
                if let target, shape != target {
                    results.append(.shapeMismatch(step: step, tensor: role, expected: target, actual: shape))
                }
            }
            check(function.tokenInput, role: "token_input", target: expected.tokenShape(step: step), cache: nil)
            check(function.cacheK, role: "cache_k", target: expected.cache, cache: firstCache)
            check(function.cacheV, role: "cache_v", target: expected.cache, cache: firstCache)
        }
        if expected.extendToken != nil, !evidence.functions.contains(where: { $0.step == "extend" }) {
            results.append(.missingStep(step: "extend"))
        }
        return results
    }
}
