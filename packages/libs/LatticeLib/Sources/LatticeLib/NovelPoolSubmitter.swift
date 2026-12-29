// NovelPoolSubmitter.swift
//
// The real pool submitter: writes each PoolSubmission as an epoch-ms-named JSON file
// into a local directory for the pool-reducer (`PoolReducer.reduce`) to
// consume (cookbook §2.2, §2.3).
//
// DESIGN: The cookbook states the pool endpoint is a config value and
// submission is fire-and-forget with no retry obligation. The reducer that
// consumes these files (`PoolReducer.reduce`) is driven on a low cadence by
// NeuronKit's `AutonomicGovernor`. The durable landing zone is
// a local directory configured via:
//   1. LATTICE_POOL_DIR environment variable (takes priority).
//   2. Application Support/com.mootx01.lattice/pool/ on Apple platforms.
//   3. XDG_DATA_HOME/mootx01/lattice/pool/ (or ~/.local/share/...) elsewhere.
//
// PARITY: on Apple both ports must reduce into one writable WordClassTable.json,
// or learned word-class rows diverge while the bundled artifacts and input bytes
// match. Other platforms resolve the pool inside the install's own base
// directory (<configuration>/lattice/pool). The two rules are
// `applePoolDirectory` and `configuredPoolDirectory` in
// NovelPoolSubmitter+PoolDirectory.swift, pinned by NovelPoolSubmitterTests.
//
// Terminal state: token drained → JSON file written to pool directory →
// file observable at endpoint → PoolReducer consumes files and
// merges novel tokens back into the WordClassTable.
//
// Use in production: call `NovelPoolSubmitter.makeDefault(now:)` to get a Submitter
// closure that writes files to the resolved pool directory, or
// `NovelPoolSubmitter.make(poolDirectory:now:)` to name the directory. Supply the
// clock at the composition root and wire the closure into NovelTokenCache.
//
// Test / embedded-host fallback: call `NovelTokenCache(... submitter: { _ in })`
// (the default no-op) — documented explicitly so future agents know the
// no-op is intentional there, not a bug.

import Foundation
import MootProductIdentity
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "LatticeLib")

/// Factory for the production novel-token pool submitter (cookbook §2.2).
///
/// Each drained `PoolSubmission` is serialised as a JSON file in the
/// configured pool directory. File names are
/// `pool_<13-digit epoch-ms>_<8 lowercase hex>.json`.
/// The clock's epoch milliseconds are floored, clamped to the 13-digit range,
/// and zero-padded so names sort by time. Equal prefixes sort by the random suffix.
///
/// Submission is fire-and-forget: if the directory cannot be created or the
/// write fails, the failure is logged at `error` level and the token data is
/// discarded for this drain cycle. No retry. No crash.
public enum NovelPoolSubmitter {

    // MARK: - Internal

    /// Maximum pool files before new submissions are discarded. Each file is
    /// one drain cycle's worth of novel tokens (~50 entries, a few KB). 500
    /// files ≈ 25k entries ≈ a few MB — generous for any realistic estate
    /// while preventing unbounded disk growth from sustained injection.
    static let maxPoolFiles = 500

    /// Writes one pool submission as a JSON file into `directory`.
    /// File name: `pool_<13-digit epoch-ms>_<8 lowercase hex>.json` (see the type doc).
    /// The prefix is derived from `now`; a fresh UUID prefix distinguishes writes
    /// sharing the same clamped millisecond.
    static func writeSubmission(_ submission: PoolSubmission, to directory: URL, now: Date) {
        // Enforcement point for the trusted-location rule. Pool files carry plaintext novel
        // tokens; a relative directory resolves against the process working
        // directory, which the process does not own. Fire-and-forget: log and
        // discard, never throw.
        guard directory.path.hasPrefix("/") else {
            log.error("novel pool: refusing relative pool dir \(directory.path); submission discarded")
            return
        }
        do {
            try FileManager.default.createDirectory(
                at: directory,
                withIntermediateDirectories: true
            )
            // Cap check: count the non-hidden entries (pool files and any subdirectory)
            // and skip if at capacity. Hidden entries, such as a leftover temp file
            // from an atomic write, do not count.
            let existing = (try? FileManager.default.contentsOfDirectory(
                at: directory,
                includingPropertiesForKeys: nil,
                options: [.skipsHiddenFiles]
            ))?.count ?? 0
            if existing >= maxPoolFiles {
                log.warning("novel pool: \(existing) files at cap (\(maxPoolFiles)); discarding submission until reducer drains")
                return
            }
            let milliseconds = (now.timeIntervalSince1970 * 1_000).rounded(.down)
            // A fixed 13-digit field preserves chronological lexical ordering.
            let maximumMilliseconds: Int64 = 9_999_999_999_999
            let epochMilliseconds: Int64
            // Clamp before narrowing: NaN and negative infinity map to zero;
            // positive infinity and larger finite values map to the ceiling.
            if milliseconds.isNaN || milliseconds <= 0 {
                epochMilliseconds = 0
            } else if milliseconds >= Double(maximumMilliseconds) {
                epochMilliseconds = maximumMilliseconds
            } else {
                epochMilliseconds = Int64(milliseconds)
            }
            let timestamp = String(format: "%013lld", epochMilliseconds)
            let shortID = UUID().uuidString.prefix(8).lowercased()
            let name = "pool_\(timestamp)_\(shortID).json"
            let dest = directory.appendingPathComponent(name)
            let data = try JSONEncoder().encode(submission)
            try data.write(to: dest, options: .atomic)
            log.debug(
                "novel pool: wrote \(submission.entries.count) entries to \(dest.lastPathComponent)"
            )
        } catch {
            // Fire-and-forget: log and discard. Never crash. The token data is
            // lost. A token re-enters the pool only if a later tag call records
            // it again; NovelTokenCache.record keeps no seen-set.
            log.error("novel pool: write failed — \(error.localizedDescription)")
        }
    }
}
