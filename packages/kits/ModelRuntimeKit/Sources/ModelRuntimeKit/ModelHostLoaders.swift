import Foundation

/// The loaders a `ModelHost` builds models with, supplied by the kits that
/// own the models; the host holds no model code.
public struct ModelHostLoaders: Sendable {
    /// Loads span encoder `model`, starting its ladder at `unit`.
    public typealias SpanEncoderLoader = @Sendable (_ model: String, _ unit: ModelComputeUnit) async throws
        -> any HostedSpanEncoder
    /// Loads pair scorer `model`, starting its ladder at `unit`.
    public typealias PairScorerLoader = @Sendable (_ model: String, _ unit: ModelComputeUnit) async throws
        -> any HostedPairScorer
    /// Loads a runtime package (a classifier, a judge, LLMLingua) and says
    /// where it landed; a judge's package is read against its template digest.
    public typealias BackendLoader = @Sendable (_ descriptor: ModelPackageDescriptor, _ judgeTemplateSHA256: String?)
        async throws -> (backend: any ModelRuntimeBackend, placement: HostedPlacement?)

    /// Span encoder loaders by model id.
    public var spanEncoders: [String: SpanEncoderLoader]
    /// Pair scorer loaders by model id.
    public var pairScorers: [String: PairScorerLoader]
    /// The loader of every runtime package no registration matches.
    public var backends: BackendLoader?
    /// The kits' runtime package loaders: a package only one matches loads
    /// through it, one none matches through `backends`, and one two or more
    /// match is not hosted (`backendLoader(for:)`).
    public var backendRegistrations: [ModelBackendRegistration]
    /// The envelope operations other kits serve on the mootai wire
    /// (`operation(for:)`).
    public var operations: [MootAIOperation]

    /// Loaders for the models a process hosts.
    public init(spanEncoders: [String: SpanEncoderLoader] = [:], pairScorers: [String: PairScorerLoader] = [:],
                backends: BackendLoader? = nil, backendRegistrations: [ModelBackendRegistration] = [],
                operations: [MootAIOperation] = []) {
        self.spanEncoders = spanEncoders
        self.pairScorers = pairScorers
        self.backends = backends
        self.backendRegistrations = backendRegistrations
        self.operations = operations
    }
}
