/// How the classifier graph pools the token span belonging to each label.
public enum LatticeClassTokenPooling: String, Sendable, Equatable, Decodable {
    /// Select the label marker at the start of the span.
    case first
    /// Give every token in the label's span equal weight.
    case average
}
