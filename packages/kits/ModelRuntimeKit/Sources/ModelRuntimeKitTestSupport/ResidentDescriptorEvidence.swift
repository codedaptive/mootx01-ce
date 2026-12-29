public struct ResidentDescriptorEvidence: Equatable, Sendable {
    public struct Tensor: Equatable, Sendable {
        public let name: String
        public let scalarType: String
        public let shape: [Int]
        public let rank: Int
        public let hasDynamicShape: Bool

        public init(name: String, scalarType: String, shape: [Int], rank: Int, hasDynamicShape: Bool) {
            self.name = name
            self.scalarType = scalarType
            self.shape = shape
            self.rank = rank
            self.hasDynamicShape = hasDynamicShape
        }

        fileprivate var json: [String: Any] {
            ["name": name, "scalar_type": scalarType, "shape": shape,
             "rank": rank, "has_dynamic_shape": hasDynamicShape]
        }
    }

    public struct Function: Equatable, Sendable {
        public let step: String
        public let function: String
        public let tokenInput: Tensor
        public let cacheK: Tensor
        public let cacheV: Tensor

        public init(step: String, function: String, tokenInput: Tensor, cacheK: Tensor, cacheV: Tensor) {
            self.step = step
            self.function = function
            self.tokenInput = tokenInput
            self.cacheK = cacheK
            self.cacheV = cacheV
        }

        fileprivate var json: [String: Any] {
            ["step": step, "function": function, "token_input": tokenInput.json,
             "cache_k": cacheK.json, "cache_v": cacheV.json]
        }
    }

    public static let schema = "resident-base-descriptor-evidence-v1"
    public let port: String
    public let runID: String
    public let functions: [Function]

    public init(port: String, runID: String, functions: [Function]) {
        self.port = port
        self.runID = runID
        self.functions = functions
    }

    public var json: [String: Any] {
        ["schema": Self.schema, "port": port, "run_id": runID, "functions": functions.map(\.json)]
    }
}
