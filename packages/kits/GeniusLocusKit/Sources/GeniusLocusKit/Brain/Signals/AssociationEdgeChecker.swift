import Foundation
import LocusKit
import SynapseKit
import CorpusKit

/// Async closure type for checking whether a persisted association already
/// exists between two drawer IDs (in either direction). Passed to
/// `VectorSimilaritySignal.spec` to suppress redundant frame emissions.
///
/// Returns `true` when an active (non-tombstoned) association edge exists
/// between `drawerIdA` and `drawerIdB` in either direction.
/// Returns `false` when no such edge exists (the pair is a new candidate).
/// Returns `false` on any error — fail-open so a transient query failure
/// does not permanently suppress a valid candidate pair.
///
/// Production callers wire `DrawerStore.hasAssociationBetweenDrawers`
/// here. Default (nil) disables the optimization; correctness is
/// preserved by the DB-level INSERT-OR-IGNORE in addAssociation.
public typealias AssociationEdgeChecker =
    @Sendable (String, String) async -> Bool
