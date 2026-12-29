// LiveTableSwapTests.swift
//
// Force-tests for the LIVE ATOMIC WordClassTable swap (cookbook §1.3/§2.2).
// These prove IN-SESSION learning: in ONE running process the same live tagger
// adopts a merged table WITHOUT a restart. Unlike NovelTokenEffectivenessTests,
// which covers pickup on the NEXT process load, the running process here adopts
// the table via WordClassTableCache.swap / reloadFromPrecedence.
//
// Determinism: tagging is deterministic given (input, table-version). A swap
// advances the version; within a version the classification is stable.

import Testing
import Foundation
@testable import LatticeLib

/// Collects the submissions a `NovelTokenCache` hands its submitter. The
/// `Submitter` closure is `@Sendable`, so the collector guards its state with a lock.
private final class CapturedSubmissions: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: [PoolSubmission] = []

    func append(_ submission: PoolSubmission) {
        lock.lock(); defer { lock.unlock() }
        stored.append(submission)
    }

    var submissions: [PoolSubmission] {
        lock.lock(); defer { lock.unlock() }
        return stored
    }
}

extension WordClassTableMutationTests {
    @Suite("Live table swap", .serialized)
    struct LiveTableSwapTests {
        init() throws {
            try LatticeTestEnvironment.prepare()
        }

        /// A token that is NOT in the bundled table and is NOT classified noun/verb
        /// by the deterministic HMM tagger — so `wordClass` returns `.other` for it
        /// until the table learns it. It carries a digit, so the HMM's observation
        /// is `NonAlpha` (→ `.other`). After the swap inserts it into the table's
        /// noun set, the constant-time fast path resolves it to `.noun`.
        private static let novelToken = "qx7zglyph"

        /// Build a table snapshot that is the current live table PLUS `extraNoun`.
        private func tablePlusNoun(_ extraNoun: String) -> WordClassTable {
            let current = WordClassTableCache.table
            var nouns = current?.nouns ?? []
            nouns.append(extraNoun)
            return WordClassTable(
                tableVersion: current?.tableVersion ?? "1.0.0",
                minOSVersion: current?.minOSVersion ?? "0.0",
                snapshotDate: current?.snapshotDate ?? "2026-01-01",
                nouns: nouns,
                verbs: current?.verbs ?? [])
        }

        @Test func inSessionLearningViaSwap() async throws {
            // Baseline: the novel token is NOT classified as a noun by the running
            // tagger (it is not in the seed table). The HMM/Apple tagger returns a
            // non-noun for the bare form.
            let before = LatticeLib.wordClass(Self.novelToken)
            #expect(before != .noun, "precondition: novel token must not be a table noun before the swap")
            let versionBefore = WordClassTableCache.version

            // LIVE SWAP: publish a new snapshot that contains the novel token as a
            // noun. No process restart, no reload — the running holder is replaced.
            WordClassTableCache.swap(tablePlusNoun(Self.novelToken))

            // The SAME live tagger now classifies the token from the table — the
            // in-session learning proof.
            let after = LatticeLib.wordClass(Self.novelToken)
            #expect(after == .noun, "in-session: the running tagger must classify the merged token from the table")
            #expect(WordClassTableCache.version > versionBefore, "swap must advance the version")

            // Restore the bundled seed so other suites see a clean table.
            WordClassTableCache.swap(WordClassTable.loadBundled())
        }

        @Test func swapAdvancesVersionMonotonically() async throws {
            let v0 = WordClassTableCache.version
            WordClassTableCache.swap(WordClassTableCache.table)
            let v1 = WordClassTableCache.version
            WordClassTableCache.swap(WordClassTableCache.table)
            let v2 = WordClassTableCache.version
            // The holder's public contract is monotonic advancement; the test
            // does not require an exact increment delta.
            #expect(v1 > v0)
            #expect(v2 > v1)
            // Within a fixed version, classification is stable (deterministic given
            // (input, table-version)).
            let a = LatticeLib.wordClass("dinner")
            let b = LatticeLib.wordClass("dinner")
            #expect(a == b)
        }

        @Test func concurrentReadsDuringSwapNoTornRead() async throws {
            // Seed a known starting table.
            WordClassTableCache.swap(WordClassTable.loadBundled())
            let learned = tablePlusNoun(Self.novelToken)

            // Run reader and swapper tasks concurrently. Each read of the novel token
            // must be the whole pre-swap (`.other`) or post-swap (`.noun`) value; a
            // torn read would surface as a crash or any other value. Scheduling does
            // not guarantee that a read overlaps a swap or that both values are observed.
            await withTaskGroup(of: Void.self) { group in
                // Readers.
                for _ in 0..<8 {
                    group.addTask {
                        for _ in 0..<400 {
                            let wc = LatticeLib.wordClass(Self.novelToken)
                            #expect(wc == .other || wc == .noun,
                                    "torn read: classification must be the whole pre- or post-swap value")
                            // Both snapshots contain this bundled token; check each read.
                            #expect(LatticeLib.wordClass("dinner") == .noun)
                        }
                    }
                }
                // Swappers.
                for _ in 0..<2 {
                    group.addTask {
                        for i in 0..<100 {
                            if i.isMultiple(of: 2) {
                                WordClassTableCache.swap(learned)
                            } else {
                                WordClassTableCache.swap(WordClassTable.loadBundled())
                            }
                        }
                    }
                }
            }

            // Restore the bundled seed.
            WordClassTableCache.swap(WordClassTable.loadBundled())
        }

        // MARK: - S-25 B4: the novel-cache stamp is the bundled version (T4)

        @Test("S-25 B4: the bundled table version matches the bundled bytes and survives a stale seed; makeNovelCache stamps it while a stale table is live")
        func bundledTableVersionMatchesBundledBytesAndSurvivesStaleSeed() throws {
            // B4: the pool submission's table_version is the version of the table the
            // reducer gates against (the bundled one), not whatever table is live in
            // this process. Publish a live table stamped "0.9.0" with the bundled
            // membership, so only the version differs, and restore the prior snapshot after.
            let bundled = try #require(WordClassTable.loadBundled(), "bundled WordClassTable must load")
            #expect(bundled.tableVersion != "0.9.0", "precondition: the stale version differs from the bundled one")
            let previous = WordClassTableCache.table
            defer { WordClassTableCache.swap(previous) }

            let stale = WordClassTable(
                tableVersion: "0.9.0",
                minOSVersion: bundled.minOSVersion,
                snapshotDate: bundled.snapshotDate,
                nouns: bundled.nouns,
                verbs: bundled.verbs)
            WordClassTableCache.swap(stale)
            #expect(WordClassTableCache.table?.tableVersion == "0.9.0",
                    "precondition: the stale table is the live table when the cache is built")

            #expect(WordClassTable.bundledTableVersion == bundled.tableVersion,
                    "bundledTableVersion must be the version of the shipped table")

            // Build the cache the way the process builds its shared one, with a capturing submitter.
            let capture = CapturedSubmissions()
            let cache = LatticeLib.makeNovelCache(submitter: { capture.append($0) })

            // Record exactly the threshold of distinct novel tokens; the cache submits at 50.
            for i in 0..<NovelTokenCache.poolSubmitThreshold {
                cache.record(token: "stampprobe\(i)", wordClass: .noun)
            }

            let submissions = capture.submissions
            #expect(submissions.count == 1, "the threshold drain submits exactly once")
            let submission = try #require(submissions.first, "a submission must reach the captured submitter")
            #expect(submission.entries.count == NovelTokenCache.poolSubmitThreshold,
                    "the submission carries the 50 recorded tokens")
            #expect(submission.tableVersion == bundled.tableVersion,
                    "the submission is stamped with the bundled version, not the live stale version")
        }
    }
}
