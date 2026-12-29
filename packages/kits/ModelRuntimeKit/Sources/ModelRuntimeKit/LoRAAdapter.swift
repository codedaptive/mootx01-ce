public struct LoRAAdapter: Sendable, Equatable {
    public let adapterID: String
    public let rank: Int
    public let alpha: Double
    public let templates: [String]
    public let tensors: [LoRATensor]
    public let installedBytes: Int64
}
