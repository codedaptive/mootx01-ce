import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SynapseKit

// MARK: - SpanEncodeEstateContext (protocol seam for bit-27 read/write)
//
// Wraps the Estate methods the duty needs. Tests inject a mock context so
// the duty's batch logic runs without a real estate.

internal protocol SpanEncodeEstateContext: Sendable {
    /// Return up to `limit` drawer items whose bit 27 (`spanIndexed`) is clear.
    func pendingSpanEncodeBatch(limit: Int) async throws -> [SpanDrawerItem]
    /// Set or clear bit 27 (`spanIndexed`) on one drawer.
    func setSpanIndexed(drawerID: String, indexed: Bool, now: Date) async throws
    /// The drawer's content as stored NOW, or `nil` when the drawer is
    /// missing or tombstoned. Read immediately before the span write so an
    /// erase or content write that landed after the pending snapshot is
    /// honoured (the liveness recheck).
    func liveSpanEncodeContent(drawerID: String) async throws -> String?
}
