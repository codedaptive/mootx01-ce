import Foundation

/// An envelope operation another kit serves on the mootai wire (for example
/// FactExtractionKit's extraction): the wire hands every request that is not
/// its own to the first registered operation that `serves` it
/// (`ModelHostLoaders.operation(for:)`). Rust twin: `model_runtime_kit::MootAIOperation`.
public struct MootAIOperation: Sendable {
    /// The operation's name, for diagnostics (`extraction`).
    public let name: String
    /// Whether this operation answers `request`.
    public let serves: @Sendable (MootAIProtocol.Request) -> Bool
    /// The chip lane a served request runs on; nil when it runs on none.
    public let unit: @Sendable (MootAIProtocol.Request, ModelHost) async -> ModelComputeUnit?
    /// The answer to a served request.
    public let answer: @Sendable (MootAIProtocol.Request, ModelHost) async -> MootAIProtocol.Response

    /// An operation named `name` answering, through `answer`, the requests
    /// `serves` accepts, on the lane `unit` names.
    public init(name: String, serves: @escaping @Sendable (MootAIProtocol.Request) -> Bool,
                unit: @escaping @Sendable (MootAIProtocol.Request, ModelHost) async -> ModelComputeUnit?,
                answer: @escaping @Sendable (MootAIProtocol.Request, ModelHost) async -> MootAIProtocol.Response) {
        self.name = name
        self.serves = serves
        self.unit = unit
        self.answer = answer
    }
}
