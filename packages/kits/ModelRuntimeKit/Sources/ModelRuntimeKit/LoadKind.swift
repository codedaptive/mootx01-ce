import Foundation

/// The kinds of load `ModelHost` guards. A load joins only a load of its own
/// kind: a span encoder and a pair scorer that share a name load separately.
enum LoadKind: Hashable, Sendable {
    case spanEncoder, pairScorer, backend, hostedModel
}
