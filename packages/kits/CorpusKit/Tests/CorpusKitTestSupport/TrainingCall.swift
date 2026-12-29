/// One recorded call on a training spy: the model, the call kind, and the texts it received.
public struct TrainingCall: Sendable {
    public let modelID: String
    public let kind: String
    public let texts: [String]
}
