// ShadowReclaimGuardProviderTests.swift
//
// CORPUSKIT_SPEC B-30 (owned building shadows), the provider owners. Each owner
// lists the building shadows of the models it owns when it starts, resumes one it
// publishes, and abandons one on any other exit.
//
// Twin vectors across ports: shadow_reclaim_guard_scoped_lsa_tests.rs
// covers T4, T5, T8, T9 and T13-T19; shadow_reclaim_guard_room_topic_tests.rs
// covers T6, T7 and T10.
//
//   T4  buildWingLSA resumes the orphan for the wing's lsa-v1/<wing> model. The stale
//       reference row the orphan left under <model>@G is replaced by the cohort.
//   T5  buildWingLSA refused on the work budget abandons the orphan. Serving is unchanged.
//   T6  RoomTopicStore.build resumes the orphan for the room's nmf-v1/<room> model.
//   T7  RoomTopicStore.build returned under the source floor abandons the orphan.
//   T8  reclaimEstateLSA ends the lsa-v1 orphan and publishes its generation.
//   T9  buildWingLSA throws at its pre-publish recheck, after it resumed the orphan. The
//       owner ends the resumed shadow before the error reaches the caller.
//   T10 RoomTopicStore.build throws at its pre-publish recheck, after it resumed the
//       orphan. The owner ends the resumed shadow before the error reaches the caller.
//   T14 reclaimEstateLSA with nothing to reclaim begins no shadow and writes no registry row.
//   T15 after a reclaim, a begin on a reopened estate issues a number above every number
//       issued before, the reclaim's own published generation included (S-288).
//   T16 a reclaim after a completed reclaim issues no number: the next begin is P + 1.
//   T17 a leftover lsa-v1 coverage row, with no basis row and no registry row, is reclaimed.
//   T18 an lsa-v1 orphan with no provider rows is ended: its generation G is published.
//   T19 lsa-v1 vectors at the serving generation, with no provider rows, are reclaimed.
//
// T4 to T10 use two storage instances on one on-disk estate. The first publishes generation 1
// for the model (S = 1) and leaves an orphan at G = 2. The second reopens the estate and
// runs the owner. T4 to T7 take the model ID from the owner's own `modelID` helper, so
// the orphan and the owner name the same model. T8 names `lsa-v1`, the estate-wide
// identity the reclaim owns.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit
import CorpusKitProviders
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("ShadowReclaimGuard provider owners: B-30 wing LSA, reclaim, and room topic",
       .serialized, .scratchDirectory)
struct ShadowReclaimGuardProviderTests {}
