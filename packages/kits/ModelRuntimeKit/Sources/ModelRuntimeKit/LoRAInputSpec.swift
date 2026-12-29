public struct LoRAInputSpec: Sendable, Equatable {
    public static let float16 = "float16"

    public let name: String
    public let layer: Int
    public let projection: String
    public let role: LoRARole
    public let shape: [Int]
    public let dtype: String

    init?(json: Any) {
        guard let tensor = LoRATensorSpec(json: json), !tensor.shape.isEmpty, tensor.shape.allSatisfy({ $0 > 0 }),
              let entry = json as? [String: Any],
              let layer = JSONIntegerLiteral.int64(entry["layer"]), layer >= 0,
              let projection = entry["projection"] as? String,
              let role = (entry["role"] as? String).flatMap(LoRARole.init(rawValue:)) else { return nil }
        self.name = tensor.name; self.layer = Int(layer); self.projection = projection
        self.role = role; self.shape = tensor.shape; self.dtype = tensor.dtype
    }
}
