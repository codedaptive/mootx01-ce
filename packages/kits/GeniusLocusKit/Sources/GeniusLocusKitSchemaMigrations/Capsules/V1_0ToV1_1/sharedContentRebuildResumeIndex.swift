#if GLK_MIGRATION_V1_0_TO_V1_1
// sharedContentRebuildResumeIndex.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

// MARK: - Rebuild resume

/// Where a resumed `drawerIndexRebuilt` step continues in `ids`, the
/// training-ordered list the step walks (`LocusDrawerCorpusContentSource
/// .activeContentIDs()`: filedAt, content bytes, id with ASCII case folded,
/// then id bytes).
///
/// The checkpoint cursor is the last id of the last committed batch of that
/// same list, so the walk continues right after the cursor's position. The
/// cursor is found by UTF-8 byte equality, not `String ==`, which treats
/// Unicode-equivalent spellings as equal: equal under the list's id order
/// (fold, then bytes) means byte-equal, and an id spelled in the other case
/// is a different stored id. Searching for "the first id greater than the
/// cursor" would be wrong here: the list is not in id order, so that search
/// skips or repeats ids.
///
/// Returns 0 for `nil` (no checkpoint yet), and `nil` when the cursor is not
/// in the list (its Drawer was retired or emptied between the interruption
/// and the resume, or the list is empty): the caller then walks the whole
/// list.
func sharedContentRebuildResumeIndex(ids: [String], cursor: String?) -> Int? {
    guard let cursor else { return 0 }
    return ids.firstIndex(where: { $0.utf8.elementsEqual(cursor.utf8) }).map { $0 + 1 }
}
#endif
