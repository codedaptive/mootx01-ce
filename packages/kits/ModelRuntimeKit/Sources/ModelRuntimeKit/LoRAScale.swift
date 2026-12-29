public enum LoRAScale {
    public static func scaled(_ bits: [UInt16], alpha: Double, rank: Int) -> [UInt16] {
        let scale = Float(alpha) / Float(rank)
        return bits.map { Float16(Float(Float16(bitPattern: $0)) * scale).bitPattern }
    }
}
