public struct LoRATensor: Sendable, Equatable {
    public let name: String
    public let shape: [Int]
    public let bits: [UInt16]
}
