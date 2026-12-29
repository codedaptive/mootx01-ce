import CorpusKit
import EideticLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {
    /// Compute and store one drawer's SSC facts — `EnrichmentStage.facts`,
    /// the bare grammar-v1 pair list (e.g. "entity: louvre, place: paris")
    /// that `SSCFacts.lexicalSupplement` tokenises into the BM25 document
    /// (contract sheet §6). Runs after every content write and before that
    /// content is indexed; NULL when no noun anchors. Empty content writes
    /// nothing. Best-effort: the drawer row is already durable, so a failed
    /// facts write is logged rather than failing the capture. `now` is the
    /// calling verb's instant; it stamps the write.
    internal func writeSSCFacts(handle: EstateHandle, drawer: Drawer, now: Date) async {
        guard !drawer.content.isEmpty else { return }
        do {
            let estate = try estate(for: handle)
            _ = try await estate.setSSCFacts(
                EnrichmentStage.facts(forContent: drawer.content), for: drawer.id, now: now)
        } catch {
            GLKLog.kit.warning("ssc_facts write failed for drawer \(drawer.id, privacy: .public): \(error, privacy: .public)")
        }
    }
}
