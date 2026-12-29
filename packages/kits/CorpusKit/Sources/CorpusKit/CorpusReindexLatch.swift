// A counts hop requires a durable rebuild request before invalidating counts.
// With LocusKit, a set flag survives claim and completion until a successful
// rebuild clears it. Without a manifest, a pending or claimed marker suffices:
// after the hop commits, the counts version itself prevents another enqueue.

import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import QueueKit
import SubstrateTypes

// OSLog category matches the CorpusKit convention (category = module name).
internal let latchLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKit")

/// The counts migration checks this stream for live work on standalone stores.
package let reindexStreamID = StreamID(rawValue: "reindex")

/// The raw key written into the estate's `manifest` table when a reindex is
/// owed. Written via `storage.rowStore` (the same PersistenceKit surface
/// `DrawerStore.setMeta` uses internally). Cleared only when a successful
/// rebuild completes — not by this function.
internal let reindexManifestKey = "corpus_reindex_required"

/// JSON payload for the reindex marker job. Opaque to QueueKit; the drain
/// worker interprets it. The job requests a full reindex across all four providers;
/// per-slot scope (§5.2) is not requested here.
internal func reindexJobPayload() -> Data {
    Data(#"{"kind":"full_reindex"}"#.utf8)
}

/// Priority for the reindex marker job. Outranks routine encode work (50)
/// so recall quality is restored promptly after a migration, without
/// starving active ingest.
///
/// Per REINDEX_REQUIRED_MIGRATION_DESIGN §3.3: "Priority needs choosing:
/// a post-migration rebuild should outrank routine encode work, since recall
/// is degraded until it completes, without starving ingest of memories the
/// user is actively writing." Encode work runs at 50; reindex chosen at 80.
internal let reindexJobPriority = 80
