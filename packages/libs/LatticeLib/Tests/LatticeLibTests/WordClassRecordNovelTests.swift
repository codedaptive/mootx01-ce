// WordClassRecordNovelTests.swift
//
// Tests for the `wordClass(_:tagger:recordNovel:)` overload.
//
// `recordNovel: false` suppresses novel-token accumulation in `sharedNovelCache`.
// This keeps private estate content processed by the HMM distillation extractor
// out of the pool pipeline (cookbook §2.2).
//
// Two invariants under test:
//   1. Tag identity: `recordNovel: false` returns the same WordClass as
//      `recordNovel: true` — only the pool side effect differs.
//   2. Non-recording: `tagNovelToken(_:tagger:recordNovel: false)` does NOT
//      call sharedNovelCache.record. `tagNovelToken` writes only to the
//      process-wide singleton, so the pool-side-effect tests observe it through
//      the `watch(token:)` / `wasRecorded(token:)` witness seam, in a serial suite.

import Foundation
import Testing
@testable import LatticeLib

// MARK: - Tag identity tests (parallelism-safe: read-only assertions)

@Suite("wordClass(_:tagger:recordNovel:) — tag identity")
struct WordClassRecordNovelTagIdentityTests {
    init() throws {
        try LatticeTestEnvironment.prepare()
    }

    /// The word class returned by the non-recording path must be byte-identical
    /// to the recording path for the same input token and tagger choice.
    /// This is the cross-port byte-identity contract: only the side effect
    /// (pool accumulation) is suppressed, never the tag result.
    @Test("novel token: recordNovel:false returns same WordClass as recordNovel:true (HMM)")
    func tagIdentityHMM_novel() {
        // "zorbliquate" is not in any shipped word-class table artifact — novel.
        let novel = "zorbliquate"
        let recording    = LatticeLib.wordClass(novel, tagger: .hmm, recordNovel: true)
        let nonRecording = LatticeLib.wordClass(novel, tagger: .hmm, recordNovel: false)
        #expect(
            recording == nonRecording,
            "recordNovel:false must return identical WordClass; got \(recording) vs \(nonRecording)"
        )
    }

    /// Table-resident tokens bypass the tagger entirely, so `recordNovel` is a
    /// no-op for them — they are never recorded in either mode.
    @Test("table-resident token: recordNovel:false returns same WordClass as recordNovel:true")
    func tagIdentityTableResident() {
        // "dinner" and "run" are canonical table residents (noun / verb).
        #expect(
            LatticeLib.wordClass("dinner", tagger: .hmm, recordNovel: false) ==
            LatticeLib.wordClass("dinner", tagger: .hmm, recordNovel: true)
        )
        #expect(
            LatticeLib.wordClass("run", tagger: .hmm, recordNovel: false) ==
            LatticeLib.wordClass("run", tagger: .hmm, recordNovel: true)
        )
    }

    /// Empty token: always .other regardless of recordNovel.
    @Test("empty token returns .other for both recordNovel values")
    func emptyTokenAlwaysOther() {
        #expect(LatticeLib.wordClass("", tagger: .hmm, recordNovel: false) == .other)
        #expect(LatticeLib.wordClass("", tagger: .hmm, recordNovel: true)  == .other)
    }
}

// MARK: - Pool side-effect tests
//
// These tests verify that `recordNovel: false` bypasses sharedNovelCache.record.
// `sharedNovelCache` is a process-wide singleton that parallel suites also write
// to, so each test registers its own token with the witness seam and asserts on
// that specific token rather than a global count. `.serialized` keeps this suite's
// assertions in order.

@Suite("wordClass(_:tagger:recordNovel:) — pool side-effect", .serialized)
struct WordClassRecordNovelPoolTests {
    init() throws {
        try LatticeTestEnvironment.prepare()
    }

    /// Core invariant: `recordNovel: false` on a unique novel token must NOT
    /// record it into `sharedNovelCache`, while `recordNovel: true` on a
    /// different unique novel token MUST record it.
    ///
    /// UUID-suffixed tokens keep the witness check free of interference from
    /// other tests that may have already recorded the same token.
    @Test("nonRecording does not record the token; recording does")
    func sequentialRecord() {
        // Unique suffix prevents re-use across test runs in the same process.
        let uid = UUID().uuidString.prefix(8)
        let nonRecordingToken = "nrtest_\(uid)_a"
        let recordingToken    = "nrtest_\(uid)_b"

        // Race-immune witness: `sharedNovelCache` is a
        // process-global other parallel suites record into and drain
        // concurrently, so a before/after global-count delta is racy. Assert
        // on whether each SPECIFIC token was recorded. `wordClass` lowercases
        // before `record`, so watch/check the lowercased form.
        let nrKey = nonRecordingToken.lowercased()
        let rKey  = recordingToken.lowercased()
        LatticeLib.sharedNovelCache.watch(token: nrKey)
        LatticeLib.sharedNovelCache.watch(token: rKey)

        // Non-recording call must NOT record this token.
        _ = LatticeLib.wordClass(nonRecordingToken, tagger: .hmm, recordNovel: false)
        #expect(
            !LatticeLib.sharedNovelCache.wasRecorded(token: nrKey),
            "recordNovel:false must not record into sharedNovelCache"
        )

        // Recording call must record this token.
        _ = LatticeLib.wordClass(recordingToken, tagger: .hmm, recordNovel: true)
        #expect(
            LatticeLib.sharedNovelCache.wasRecorded(token: rKey),
            "recordNovel:true must record into sharedNovelCache"
        )
    }

    /// Internal dispatch path: `tagNovelToken(_:tagger:recordNovel:false)` must
    /// not record the token into `sharedNovelCache`. Tests the internal method
    /// directly via @testable import.
    @Test("tagNovelToken internal: recordNovel:false does not record the token")
    func tagNovelTokenInternalNonRecording() {
        let uid = UUID().uuidString.prefix(8)
        let token = "nrint_\(uid)"

        // Race-immune: assert this specific token was not recorded, not a
        // global-count delta. record() receives the
        // lowercased form.
        let key = token.lowercased()
        LatticeLib.sharedNovelCache.watch(token: key)
        _ = LatticeLib.tagNovelToken(token, tagger: .hmm, recordNovel: false)
        #expect(
            !LatticeLib.sharedNovelCache.wasRecorded(token: key),
            "tagNovelToken(recordNovel:false) must not record into sharedNovelCache"
        )
    }
}
