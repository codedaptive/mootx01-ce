/// The static limits and pooling mode the classifier runs under.
public struct LatticeClassifierShape: Sendable, Equatable {
    /// Label rows the exported graph pools; requests may use fewer.
    public let labelCapacity: Int
    /// Token positions per window, specials and label block included.
    public let sequenceLength: Int
    /// Logits are divided by this before the sigmoid (1 leaves them unscaled).
    public let temperature: Double
    /// The pooling operation applied to every label span.
    public let classTokenPooling: LatticeClassTokenPooling
    /// Creates a shape with an explicitly selected pooling mode.
    public init(labelCapacity: Int, sequenceLength: Int, temperature: Double, classTokenPooling: LatticeClassTokenPooling) {
        self.labelCapacity = labelCapacity; self.sequenceLength = sequenceLength; self.temperature = temperature
        self.classTokenPooling = classTokenPooling
    }
    /// The pinned lattice classifier graph: 14 label rows, 1,024 tokens,
    /// temperature 1 (raw logits), average pooling.
    public static let pinned = LatticeClassifierShape(labelCapacity: 14, sequenceLength: 1024, temperature: 1, classTokenPooling: .average)
}
