// CommunityReviewCoordinator+resolveDuplicate.swift
// One function of 157 lines, kept whole under the small-files conversion's no-logic-change rule.
// The moot_community_review_resolve_duplicate endpoint (CORE-05).

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Review")

extension CommunityReviewCoordinator {

    // MARK: - Endpoint: moot_community_review_resolve_duplicate

    /// Resolve a duplicate group by applying a resolution choice.
    ///
    /// Preconditions:
    ///   1. sessionID must exist → else refused.
    ///   2. groupID must be a valid duplicate group for this session → else refused.
    ///   3. choiceID must be a valid choice for this group → else refused.
    ///   4. Group must not already be resolved → alreadyApplied.
    ///   5. Current estate fingerprint must match session.sourceEstateState → else staleSession.
    ///      Because the group id derives from the fingerprint, a changed estate
    ///      fails step 2 first and answers refused("action-refused"); this check
    ///      is a backstop that a matching group already satisfies.
    ///   6. Estate effect: archive older duplicate drawers in the estate,
    ///      under the caller's unlock (LOCUSKIT_SPEC § B-8c). A drawer the
    ///      estate refuses because it was ever accepted (S-3) is kept, as is
    ///      any lineage sibling an expunge keeps; a lineage sibling outside the
    ///      unlock (above it, or not public to an exportable-only caller) is
    ///      skipped and counted, never named. An older drawer raised out of the
    ///      unlock after the session leaves the filtered set, which changes the
    ///      session id the group id derives from, so the group no longer
    ///      validates and steps 2-3 answer refused("action-refused"); only a
    ///      write that commits between the drawer read and the tombstone's
    ///      transaction makes the store skip an older drawer, which is counted
    ///      too. When no older drawer was tombstoned, nothing
    ///      changed → refused("ever-accepted") if any was refused for S-3, else
    ///      refused("above-unlock").
    ///   7. Mark group as resolved in sidecar; persist. Any kept drawer or any
    ///      skip makes the outcome partiallyApplied(keptMemoryIDs:skippedCount:),
    ///      else applied. A failed write → failed(unexpected-failure) (S-648).
    ///
    /// Estate write (step 6) happens BEFORE the sidecar mark (step 7). If the
    /// sidecar write fails or the daemon restarts between the two writes, the
    /// estate reflects the resolution while the sidecar does not: the next
    /// session does not surface the now-tombstoned drawers as duplicates, so
    /// the group does not re-appear.
    public func resolveDuplicate(groupID: UUID, choiceID: UUID, sessionID: UUID,
                                 unlock: CommunityReviewUnlock, now: Date) async -> JSONValue {
        let groupIDStr = groupID.uuidString.lowercased()
        let sessionIDStr = sessionID.uuidString.lowercased()

        var state = readState()

        // 1. Session must exist.
        guard var persisted = state.sessions[Self.sidecarKey(sessionIDStr, unlock)] else {
            return ReviewActionOutcome.refused(reason: "action-refused").toJSONValue()
        }

        // 4 (early). Already resolved → alreadyApplied (idempotent).
        //
        // Runs before group/choice validation (steps 2-3): once a group is resolved, its
        // older drawers are tombstoned and the group is no longer detectable, so validation
        // would wrongly answer "refused" instead of "alreadyApplied".
        if persisted.resolvedGroupIDs.contains(groupIDStr) {
            return ReviewActionOutcome.alreadyApplied.toJSONValue()
        }

        // 2 & 3. Validate groupID and choiceID against the session's duplicate groups.
        // Returns the validated group (needed for step 6) and which choice was selected.
        let drawers: [Drawer]
        let handle: EstateHandle
        do {
            handle = try await requireHandle()
            drawers = try await host.kit.allDrawers(in: handle).filter(unlock.admits)
        } catch {
            log.error("review_resolve_duplicate: estate access failed: \(error, privacy: .public)")
            return ReviewActionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        // Regenerate the session (engine is pure) to validate group/choice IDs and
        // retrieve the group so we know which drawers to archive (step 6).
        guard let (group, choiceIndex) = findValidatedDuplicateGroup(
            groupID: groupID,
            choiceID: choiceID,
            drawers: drawers,
            persisted: persisted
        ) else {
            return ReviewActionOutcome.refused(reason: "action-refused").toJSONValue()
        }

        // 5. Staleness check.
        // Mirror the engine's activeDrawers filter: non-tombstoned AND not system-origin.
        // System-origin drawers are excluded from fingerprinting.
        let activeDrawers = drawers.filter { $0.tombstonedAt == nil && !$0.addedBy.hasPrefix("system:") }
        let currentFingerprint = CommunityReviewEngine.estateFingerprint(activeDrawers: activeDrawers)
        guard currentFingerprint == persisted.sourceEstateState else {
            return ReviewActionOutcome.staleSession.toJSONValue()
        }

        // 6. Estate effect: archive the older drawer(s) in the group.
        //
        // group.recordIDs is sorted newest-first (recordIDs[0] = newest, per the engine's
        // makeGroup() which sorts by filedAt DESC then id ASC). We archive all but the
        // newest — dropping recordIDs[0] from the archive list.
        //
        // Choice 0 ("Keep the newer record and archive the older one."): archive older only.
        // Choice 1 ("Merge content into the newer record and archive the older one."):
        //   this review path currently records the same archive effect as choice 0;
        //   content merge is not implemented in the duplicate-resolution semantics.
        //
        // LOCUSKIT_SPEC § S-3: an older drawer that was ever accepted is
        // refused by the estate (`VerbError.everAcceptedRefused`) and kept, and
        // the walk goes on; a lineage sibling an expunge keeps is listed from
        // its `refusedSiblingIDs`. The kept ids make the outcome partial.
        //
        // The sensitivity rule (LOCUSKIT_SPEC § B-8c): the
        // review tombstones under the caller's real unlock, the one the
        // session was built under (`unlock`, from the verified dispatcher).
        // The storage tombstone reads each record inside its transaction: a
        // lineage sibling outside the unlock is skipped and counted, never
        // named. An older drawer raised out of the unlock after the session
        // was already answered refused("action-refused") at steps 2-3 (its
        // group no longer validates); one raised by a write that commits
        // between the drawer read and the tombstone is skipped (zero
        // tombstoned) and counted the same way. Any skip makes the outcome
        // partial, and the count is reported back.
        //
        // keptMemoryIDs names the older drawers the resolution kept. A kept
        // older drawer's id is one the session already showed, but the list
        // is not a repeat of the session: the session showed it as a
        // duplicate to archive, and only this list says it was kept. Lineage
        // siblings an expunge kept are named too; the session never showed
        // those.
        let olderDrawerIDs = group.recordIDs.dropFirst()
        var erasedCount = 0
        var keptIDs: [String] = []
        var skippedCount = 0
        var everAcceptedKept = false
        for drawerID in olderDrawerIDs {
            // Drawer IDs are stored in the estate as the raw UUID().uuidString format
            // (uppercase, e.g. "A3B4C5D6-…"). SQLite's = operator is case-sensitive
            // for text columns, so we must NOT lowercase the ID — using lowercase
            // would produce "drawer not found" from the estate query even though the
            // drawer exists. Pass the Swift UUID's .uuidString directly.
            let drawerIDStr = drawerID.uuidString  // uppercase — matches the stored format
            do {
                let outcome = try await host.kit.expunge(
                    handle,
                    ExpungeFrame(rowID: drawerIDStr, reason: "duplicate-resolution", confirmation: true,
                                 sensitivityCeiling: unlock.maximumSensitivity,
                                 exportableOnly: unlock.exportableOnly),
                    now: now
                )
                skippedCount += outcome.skippedAboveUnlock + outcome.skippedNotExportable
                guard outcome.tombstonedCount > 0 else {
                    // The older drawer itself was outside the unlock: it is
                    // skipped and counted, not kept by name (§ B-8c).
                    log.debug("review_resolve_duplicate: skipped one older drawer outside the caller's unlock")
                    continue
                }
                erasedCount += 1
                keptIDs.append(contentsOf: outcome.refusedSiblingIDs.map { $0.lowercased() })
                log.debug("review_resolve_duplicate: archived drawerID=\(drawerIDStr, privacy: .public) choiceIndex=\(choiceIndex, privacy: .public) keptSiblings=\(outcome.refusedSiblingIDs.count, privacy: .public) skipped=\(outcome.skippedAboveUnlock + outcome.skippedNotExportable, privacy: .public)")
            } catch VerbError.everAcceptedRefused {
                everAcceptedKept = true
                keptIDs.append(drawerIDStr.lowercased())
                log.debug("review_resolve_duplicate: kept drawerID=\(drawerIDStr, privacy: .public): ever accepted (S-3)")
            } catch {
                log.error("review_resolve_duplicate: archive failed drawerID=\(drawerIDStr, privacy: .public) error=\(error, privacy: .public)")
                return ReviewActionOutcome.failed(reason: "unexpected-failure").toJSONValue()
            }
        }

        // No older drawer was tombstoned: every one was ever accepted (S-3) or
        // outside the caller's unlock. The group stays open and the caller is
        // told why; a mix reports the S-3 reason, which the owner can act on.
        if erasedCount == 0 {
            return ReviewActionOutcome.refused(reason: everAcceptedKept ? "ever-accepted" : "above-unlock").toJSONValue()
        }

        // 7. Sidecar mark (AFTER estate write, not before).
        // If this write fails, or the daemon crashes between step 6 and step 7,
        // the estate is correct (older drawers tombstoned) but the sidecar does
        // not mark the group resolved. A failed write is answered
        // failed(unexpected-failure); on the next session generation the
        // tombstoned drawers are not active, so the duplicate group does not appear.
        persisted.resolvedGroupIDs.append(groupIDStr)
        state.sessions[Self.sidecarKey(sessionIDStr, unlock)] = persisted
        do {
            try writeState(state)
        } catch {
            return ReviewActionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        log.debug("review_resolve_duplicate: resolved groupID=\(groupIDStr, privacy: .public) sessionID=\(sessionIDStr, privacy: .public) choiceIndex=\(choiceIndex, privacy: .public) kept=\(keptIDs.count, privacy: .public)")
        // A resolution that kept any drawer or skipped any record is partial
        // (LOCUSKIT_SPEC B-8b: a partial expunge is never summarised as
        // success; § B-8c: skipped records are counted, never named).
        return (keptIDs.isEmpty && skippedCount == 0
                ? ReviewActionOutcome.applied
                : .partiallyApplied(keptMemoryIDs: keptIDs, skippedCount: skippedCount))
            .toJSONValue()
    }
}
