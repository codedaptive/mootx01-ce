import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SynapseKit

/// Production adapter wrapping `LocusKit.Estate`.
///
/// `pendingSpanEncodeBatch`: the next `limit` work items straight from
/// LocusKit's `spanIndexDebtBatch` (active, non-empty, bit 27 clear, ordered
/// by id, filtered in storage). Walking every active drawer and testing the
/// bit here instead re-read every drawer already encoded on every batch.
///
/// `setSpanIndexed`: calls `estate.setSpanIndexed(drawerId:now:)`, which sets
/// bit 27 on the row and stamps the write with the duty's `now`.
internal struct EstateSpanContext: SpanEncodeEstateContext {
    let estate: LocusKit.Estate

    func pendingSpanEncodeBatch(limit: Int) async throws -> [SpanDrawerItem] {
        try await estate.spanIndexDebtBatch(limit: limit)
            .map { SpanDrawerItem(id: $0.id, content: $0.content) }
    }

    func setSpanIndexed(drawerID: String, indexed: Bool, now: Date) async throws {
        // Bit 27 is set here and cleared by the content write and by
        // `EncoderModelStore.activate` (contract sheet §5); the duty never
        // clears it itself.
        guard indexed else { return }
        _ = try await estate.setSpanIndexed(drawerId: drawerID, now: now)
    }

    func liveSpanEncodeContent(drawerID: String) async throws -> String? {
        // `drawerById` returns tombstoned rows unfiltered; the tombstone
        // stamp is the erase signal, the (zeroed) content is not consulted.
        guard let drawer = try await estate.drawerById(rowID: drawerID),
              drawer.tombstonedAt == nil else { return nil }
        return drawer.content
    }
}
