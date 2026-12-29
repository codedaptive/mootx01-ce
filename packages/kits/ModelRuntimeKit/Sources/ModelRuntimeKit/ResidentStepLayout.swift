public struct ResidentStepLayout: Sendable, Equatable {
    public static let stateNames = ["cache_k", "cache_v"]
    public static let presentPrefix = "present_"

    public let names: [String]
    public let shape: [Int]
    public let elementType: String
    public let extendChunkLength: Int?
    public var kvMax: Int { shape[3] }

    public init(names: [String], shape: [Int], elementType: String, extendChunkLength: Int?) throws(RuntimeFailure) {
        guard shape.count == 5, shape.allSatisfy({ $0 > 0 }),
              elementType == LoRAInputSpec.float16,
              extendChunkLength.map({ $0 > 0 }) ?? true else { throw .assetMismatch }
        self.names = names
        self.shape = shape
        self.elementType = elementType
        self.extendChunkLength = extendChunkLength
    }
}
