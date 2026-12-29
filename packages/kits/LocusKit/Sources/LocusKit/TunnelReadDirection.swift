import Foundation
import SubstrateKernel

/// Which endpoint of a tunnel a batched read matches a drawer id against.
///
/// A read parameter, not a stored axis: it is distinct from
/// `TunnelDirection`, which decodes bits 0–2 of `operationalBitmap`
/// (directional / bidirectional / symmetric / hub). `outgoing` matches the
/// drawer as the tunnel's source, `incoming` as its target, `both` as either.
public enum TunnelReadDirection: String, Sendable, Codable, CaseIterable {
    /// The drawer is the tunnel's `sourceDrawerId`.
    case outgoing
    /// The drawer is the tunnel's `targetDrawerId`.
    case incoming
    /// The drawer is either endpoint.
    case both
}
