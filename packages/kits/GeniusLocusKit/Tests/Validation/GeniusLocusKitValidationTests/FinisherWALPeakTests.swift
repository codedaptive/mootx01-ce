// FinisherWALPeakTests.swift
//
// Validation measure: the peak size in bytes of the write-ahead log of every
// estate `.sqlite` file (the estate file and its queue sibling) while the
// `mootx01 drain` finisher's heavy duties run with the duty checkpoint bound
// at `boundPages` (1,000 pages, SQLite's default auto-checkpoint size).
//
// The estate has 6,000 drawers so that its estate log passes the 1,000-page
// bound, which the test asserts; the smallest size that does is not measured.
//
// Threshold: 32 MiB, `limitBytes` here (Rust `LIMIT_BYTES`): the bound plus
// one transaction, the largest of the run being one re-embed slice
// (`CorpusContentEngine.writeTransactionRecords` records). The SPEC's
// finisher bullet (docs/reference/GENIUSLOCUSKIT_SPEC.md:7888-7902, `mootx01
// drain`: every write-ahead log is checkpointed into its database) states no
// peak threshold; the threshold is this test's.
//
// The peak is sampled from the file system on a thread every 2 ms, so it is
// a measurement, not a deterministic outcome. Twin of GLK Rust
// `rust/tests/validation/finisher_wal_peak_tests.rs`.

import Foundation
import GeniusLocusKitTestSupport
import Testing
@testable import GeniusLocusKit

@Suite("Finisher WAL peak")
struct FinisherWALPeakTests {

    private static let now = Date(timeIntervalSince1970: 1_800_000_000)
    /// The duty checkpoint bound in pages (4 MB): twin of Rust `BOUND_PAGES`.
    private static let boundPages = 1_000
    /// The bound plus one re-embed slice: twin of Rust `LIMIT_BYTES`.
    private static let limitBytes: Int64 = 32 * 1024 * 1024

    /// The bound is lowered through the test seam so a small estate crosses
    /// it many times while the finisher's heavy stages run in its order
    /// (`runFinisherStages`). The limit is the bound plus one re-embed slice.
    /// Twin of Rust `finisher_duties_keep_every_wal_within_its_bound`.
    @Test("the finisher's rebuild, re-bin, sweep and retrain keep every WAL within its bound")
    func finisherDutiesKeepEveryWALWithinItsBound() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("finisher-wal-peak-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        // Ten rooms of 600 drawers: every room is past the chest capacity
        // (500), so the re-bin has work, and the sweep scores what it leaves.
        let (kit, handle) = try await openDrainEstate(root, drawers: 6_000, now: Self.now)
        // The pre-step empties every log, so every byte the sampler sees is
        // the finisher's.
        let sampler = WALSampler(directory: root)
        _ = try await runFinisherStages(kit, handle, root: root, boundPages: Self.boundPages, now: Self.now) {
            sampler.start()
        }
        let peaks = sampler.stop()

        #expect((peaks["estate.sqlite-wal"] ?? 0) > Int64(Self.boundPages) * 4096,
                "the finisher wrote past the bound, so the bound was exercised: \(peaks)")
        for (name, peak) in peaks {
            #expect(peak <= Self.limitBytes,
                    "\(name) reached \(peak) bytes, past the bound plus one transaction (\(Self.limitBytes))")
        }
        try await kit.close(handle)
    }
}

/// Reads the size of every `-wal` file in a directory every 2 ms on its own
/// thread and keeps each file's peak.
private final class WALSampler: @unchecked Sendable {
    private let directory: URL
    private let lock = NSLock()
    private var peaks: [String: Int64] = [:]
    private var stopping = false
    private let done = DispatchSemaphore(value: 0)
    init(directory: URL) { self.directory = directory }

    func start() {
        Thread { [self] in
            while !lock.withLock({ stopping }) {
                let names = (try? FileManager.default.contentsOfDirectory(atPath: directory.path)) ?? []
                for name in names where name.hasSuffix("-wal") {
                    let size = ((try? FileManager.default.attributesOfItem(
                        atPath: directory.appendingPathComponent(name).path)[.size]) as? Int64) ?? 0
                    lock.withLock { peaks[name] = max(peaks[name] ?? 0, size) }
                }
                usleep(2_000)
            }
            done.signal()
        }.start()
    }

    /// Stop sampling and return each file's peak in bytes.
    func stop() -> [String: Int64] {
        lock.withLock { stopping = true }
        done.wait()
        return lock.withLock { peaks }
    }
}
