// AriaV2LensLowerTests+ContradictionLensOrderTests+StoredMilliseconds.swift: moot_lens_contradiction order decided by the stored ISO8601 millisecond: differing texts, identical texts, and a pre-epoch residue that ties.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP
import SubstrateTypes

extension ContradictionLensOrderTests {
    /// Two facts whose STORED ISO8601 text differs by exactly one millisecond.
    /// The sort must put the earlier fact first regardless of the object string.
    ///
    /// Fixture values chosen so the earlier fact carries the alphabetically LATER
    /// object ("zeta") and the later fact carries the alphabetically EARLIER
    /// object ("alpha"). Without time-order dominance the result would be reversed.
    ///
    /// Expected stored texts are derived by running the same format-and-parse
    /// round trip the production sort key normalises to, so the test does not
    /// hard-code reasoning about the formatter.
    @Test("contradiction_objects_order_by_time_when_stored_milliseconds_differ")
    func contradictionObjectsOrderByTimeWhenStoredMillisecondsDiffer() async throws {
        let (kit, handle) = try await openEstate()
        let formatter = ISO8601DateFormatter()
        formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]

        // Two instants exactly 1 ms apart. Both are integral-millisecond Dates so
        // the format-and-parse round trip changes nothing — no rounding ambiguity.
        let earlier = Date(timeIntervalSince1970: 1_400_000_000.002)   // "zeta" is filed first
        let later   = Date(timeIntervalSince1970: 1_400_000_000.003)   // "alpha" is filed later

        // Derive expected stored texts from the round trip, not from hand reasoning.
        let earlierStr = formatter.string(from: earlier)
        let laterStr   = formatter.string(from: later)
        let earlierMs  = (formatter.date(from: earlierStr)!.timeIntervalSince1970 * 1000).rounded()
        let laterMs    = (formatter.date(from: laterStr)!.timeIntervalSince1970 * 1000).rounded()
        // Premise: stored texts must differ by exactly 1 ms for the test to discriminate.
        #expect(
            laterMs - earlierMs == 1,
            "test premise: stored texts must differ by 1 ms; got \(earlierStr) and \(laterStr)")

        _ = try await kit.captureKGFact(
            handle,
            subject: "time-order-subject",
            predicate: "time-order-pred",
            object: "zeta",
            now: earlier)
        _ = try await kit.captureKGFact(
            handle,
            subject: "time-order-subject",
            predicate: "time-order-pred",
            object: "alpha",
            now: later)

        let service = AriaV2LensLowerService(
            authority: AriaV2GeniusLocusLensLowerAuthority(kit: kit, handle: handle),
            context: .init(estateID: handle.estateUUID, now: Date()))
        let request = try AriaV2RecallLensRequest(
            tool: AriaV2RecallLensOperation.lensContradiction.rawValue,
            arguments: .object([:]))
        let response = try await service.execute(request)

        let data = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        let groups = try #require(
            data?["conflictingFacts"]?.arrayValue,
            "conflictingFacts array must be present in the response")
        #expect(groups.count == 1, "exactly one conflicting group; got: \(groups)")

        let objects = try #require(
            groups.first?.objectValue?["objects"]?.arrayValue,
            "objects array must be present in the first conflicting group")
        let objectStrings = objects.compactMap(\.stringValue)
        // Earlier stored ms must come first; "zeta" precedes "alpha" by time.
        #expect(
            objectStrings == ["zeta", "alpha"],
            "time order must dominate when stored texts differ by 1 ms; got: \(objectStrings)")
    }

    /// Two facts whose STORED ISO8601 text is identical. The filedAt values
    /// round to the same millisecond. The UTF-8 byte-order tie-break must decide.
    ///
    /// Fixture: one fact has a sub-ms residue that rounds DOWN to the same stored
    /// text as the exact-millisecond fact. Object "zeta" gets the exact instant;
    /// object "alpha" gets the sub-ms offset. Both store identically. UTF-8 order
    /// puts "alpha" before "zeta".
    ///
    /// Expected stored texts are derived by running the format-and-parse round trip,
    /// not by hand reasoning, so the test pins observable behaviour not assumed
    /// arithmetic.
    @Test("contradiction_objects_tie_break_when_stored_texts_identical")
    func contradictionObjectsTieBreakWhenStoredTextsIdentical() async throws {
        let (kit, handle) = try await openEstate()
        let formatter = ISO8601DateFormatter()
        formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]

        // "zeta" — exact millisecond, no residue.
        // "alpha" — 0.4 ms sub-residue that rounds DOWN to the same stored text.
        let exact       = Date(timeIntervalSince1970: 1_400_000_000.002)
        let withResidue = Date(timeIntervalSince1970: 1_400_000_000.0024)

        // Derive stored texts and verify they are identical (the test premise).
        let exactStr   = formatter.string(from: exact)
        let residueStr = formatter.string(from: withResidue)
        #expect(
            exactStr == residueStr,
            "test premise: both dates must produce the same stored text; got \(exactStr) vs \(residueStr)")

        _ = try await kit.captureKGFact(
            handle,
            subject: "tie-break-subject",
            predicate: "tie-break-pred",
            object: "zeta",
            now: exact)
        _ = try await kit.captureKGFact(
            handle,
            subject: "tie-break-subject",
            predicate: "tie-break-pred",
            object: "alpha",
            now: withResidue)

        let service = AriaV2LensLowerService(
            authority: AriaV2GeniusLocusLensLowerAuthority(kit: kit, handle: handle),
            context: .init(estateID: handle.estateUUID, now: Date()))
        let request = try AriaV2RecallLensRequest(
            tool: AriaV2RecallLensOperation.lensContradiction.rawValue,
            arguments: .object([:]))
        let response = try await service.execute(request)

        let data = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        let groups = try #require(
            data?["conflictingFacts"]?.arrayValue,
            "conflictingFacts array must be present in the response")
        #expect(groups.count == 1, "exactly one conflicting group; got: \(groups)")

        let objects = try #require(
            groups.first?.objectValue?["objects"]?.arrayValue,
            "objects array must be present in the first conflicting group")
        let objectStrings = objects.compactMap(\.stringValue)
        // Both dates round to the same stored ms; UTF-8 byte order decides.
        // "alpha" (0x61...) < "zeta" (0x7A...) in UTF-8.
        #expect(
            objectStrings == ["alpha", "zeta"],
            "UTF-8 tie-break must decide when stored texts are identical; got: \(objectStrings)")
    }

    /// Discriminates .rounded() (round-nearest) from .rounded(.down) (floor) for
    /// the specific pre-epoch pair where the two sort-key expressions differ.
    ///
    /// Two facts share (subject, predicate).
    ///   "zeta"  filed at Date(timeIntervalSince1970: -1.0004)
    ///   "alpha" filed at Date(timeIntervalSince1970: -1.0)
    ///
    /// "zeta" is filed FIRST so insertion order cannot produce the expected result.
    ///
    /// What each sort key expression gives for these two instants:
    ///   floor  -> floor(-1000.4) = -1001 and floor(-1000.0) = -1000
    ///            different keys, time order decides, ["zeta", "alpha"]  (WRONG)
    ///   round  -> round(-1000.4) = -1000 and round(-1000.0) = -1000
    ///            equal keys, UTF-8 tie-break decides, ["alpha", "zeta"] (RIGHT, and what SQLite stores)
    ///
    /// The premise (both dates persist to the same millisecond) is derived at
    /// runtime via ISO8601DateFormatter round-trip and asserted before facts are
    /// filed. If the premise ever stops holding the test fails loudly at that
    /// assertion rather than silently testing something else.
    @Test("contradiction_objects_pre_epoch_sub_millisecond_residue_ties_at_the_persisted_millisecond")
    func contradictionObjectsPreEpochSubMillisecondResidueTiesAtThePersistedMillisecond() async throws {
        let (kit, handle) = try await openEstate()

        // Derive the persisted strings for both dates at runtime so that if the
        // formatter's rounding behaviour ever changes the premise check fires,
        // not a silent wrong-thing test.
        let formatter = ISO8601DateFormatter()
        formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        let dateZeta  = Date(timeIntervalSince1970: -1.0004)
        let dateAlpha = Date(timeIntervalSince1970: -1.0)
        let strZeta   = formatter.string(from: dateZeta)
        let strAlpha  = formatter.string(from: dateAlpha)
        // Premise: both dates must persist to the same ISO8601 millisecond string.
        // If this ever fails, the test's discriminating premise no longer holds
        // and the expected result below is wrong.
        #expect(
            strZeta == strAlpha,
            "test premise: -1.0004 s and -1.0 s must produce identical persisted strings; got \(strZeta) vs \(strAlpha)")

        // File "zeta" first so insertion order alone cannot produce the expected
        // ["alpha", "zeta"] result.
        _ = try await kit.captureKGFact(
            handle,
            subject: "pre-epoch-residue-tie-subject",
            predicate: "pre-epoch-residue-tie-pred",
            object: "zeta",
            now: dateZeta)
        _ = try await kit.captureKGFact(
            handle,
            subject: "pre-epoch-residue-tie-subject",
            predicate: "pre-epoch-residue-tie-pred",
            object: "alpha",
            now: dateAlpha)

        let service = AriaV2LensLowerService(
            authority: AriaV2GeniusLocusLensLowerAuthority(kit: kit, handle: handle),
            context: .init(estateID: handle.estateUUID, now: Date()))
        let request = try AriaV2RecallLensRequest(
            tool: AriaV2RecallLensOperation.lensContradiction.rawValue,
            arguments: .object([:]))
        let response = try await service.execute(request)

        let data = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        let groups = try #require(
            data?["conflictingFacts"]?.arrayValue,
            "conflictingFacts array must be present in the response")
        #expect(groups.count == 1, "exactly one conflicting group must exist; got: \(groups)")

        let objects = try #require(
            groups.first?.objectValue?["objects"]?.arrayValue,
            "objects array must be present in the first conflicting group")
        let objectStrings = objects.compactMap(\.stringValue)
        // Both dates persist to the same millisecond (-1000 ms). The UTF-8
        // tie-break decides: "alpha" (0x61) < "zeta" (0x7A).
        // Under floor (-1001 and -1000, different keys) time order would give
        // ["zeta", "alpha"] — the wrong answer for the persisted data.
        #expect(
            objectStrings == ["alpha", "zeta"],
            "pre-epoch facts tied at the persisted millisecond must sort by UTF-8 byte order; got: \(objectStrings)")
    }
}
