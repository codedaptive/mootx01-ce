// ParallelCaptureMode.swift
//
// A data-transfer type the migration verbs of the GeniusLocusKit migration API
// (runParallel, verifyMigration) produce and consume — no estate logic here.

import Foundation

// MARK: - ParallelCaptureMode

/// Controls how captures are routed during a dual-estate parallel run.
///
/// A parallel run keeps a source (the old estate) and a target (the new
/// estate) open simultaneously. The mode decides which estate receives
/// new captures and which estate serves reads. Typically migration
/// operators start in `.writeToTarget`, optionally advance to
/// `.mirrorBoth` for a verification window, then promote the target to
/// primary.
public enum ParallelCaptureMode: Sendable, Codable {
    /// All new captures go to the target estate only. The source is
    /// kept open for reads but receives no new writes. This is the
    /// typical mode at the start of a migration: new content builds up
    /// in the target while the source is being verified.
    case writeToTarget

    /// New captures go to the target; reads that miss the target fall
    /// through to the source. Models a "shadow read" window where the
    /// target is becoming the authority but the source is still the
    /// safety net.
    case readFromSource

    /// New captures go to both estates simultaneously. Useful for
    /// short-lived dual-write verification windows where both estates
    /// must stay in sync before the source is decommissioned.
    case mirrorBoth
}
