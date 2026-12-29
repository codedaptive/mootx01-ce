// GeniusLocusKit+tunnelsAmong.swift
//
// One handle-scoped atomic of composed recall. The set, and the rule that
// only `hydrateUnits` reads bodies, are in GeniusLocusKit+chainWalk.swift's header.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Active tunnels of `kinds` whose two ends are both in `ids`, in the
    /// read's `filedAt` then id order: one batched outgoing read over `ids`
    /// (every tunnel with both ends in the set has its source in it).
    func tunnelsAmong(_ handle: EstateHandle, ids: [String], kinds: Set<TunnelKind>) async throws -> [Tunnel] {
        _ = try estate(for: handle)
        try requireMountedForRead(handle)
        guard !ids.isEmpty, !kinds.isEmpty else { return [] }
        let members = Set(ids.map { $0.lowercased() })
        return try await activeTunnels(in: handle, kinds: kinds, touching: ids, direction: .outgoing)
            .filter { tunnel in
                guard let source = tunnel.sourceDrawerId, let target = tunnel.targetDrawerId else { return false }
                return members.contains(source.lowercased()) && members.contains(target.lowercased())
            }
    }
}
