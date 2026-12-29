// DreamCommand+DreamDuties.swift
//
// DreamCommand.payDreamDuties: the Class B duty half of a dream pass, one
// bounded batch of each duty, span encode last (GENIUSLOCUSKIT_SPEC
// § DUTY_LIFECYCLE). Rust twin: the duty kinds
// run_one_dreaming_cycle_with_after_open.rs passes to pay_dream_duties.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import NeuronKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import MootInstallerCore
import MootEstateOpen
import FactExtractionKit
import MootFactExtractorActivation
import MootProductIdentity
import Darwin

extension DreamCommand {
    /// Pays one bounded batch of each Class B duty on `handle`, in order: subject backfill (only when
    /// a subject producer is registered), chest re-bin, anomaly sweep, wing-lexicon, room-topics,
    /// then span encode. Each is its own stage: a refused duty stamp passes up as
    /// `DreamDutyRefusal`; an estate that closes under one logs the closed-estate line and ends the
    /// pass with `ExitCode.failure`; any other error warns and the next duty runs. Every batch runs
    /// as a claimed QueueKit job (DutyQueue); the settle loop is `mootx01 drain`. Lines go to `log`.
    static func payDreamDuties(
        kit: GeniusLocusKit, handle: EstateHandle, now: Date, log: @escaping @Sendable (String) -> Void
    ) async throws {
        // Subject debt is paid only when a producer is registered (the serve
        // layer registers the Apple rider by default); settled-skip converges
        // across passes. No rider → silent skip.
        if await kit.subjectProducerPipeline(for: handle) != nil {
            try await Self.runDreamStage("subject backfill", refusing: .subjectBackfill, log: log) {
                _ = try await kit.enqueueDuty(.subjectBackfill, in: handle, now: now)
                let sweep = try await kit.drainDuty(.subjectBackfill, in: handle, now: now)
                if sweep.jobsRun > 0 {
                    log("mootx01 dream: subject backfill — \(sweep.unitsPaid) written, "
                        + "\(sweep.remainingDebt) remaining")
                }
            }
        }
        // One chest re-bin batch (rooms with a container at capacity,
        // `DutyLimits.chestRebinBatch` of them), then one anomaly-sweep batch:
        // containers touched since their last scoring,
        // `DutyLimits.anomalySweepChests` of them.
        try await Self.runDreamStage("chest re-bin", refusing: .chestRebin, log: log) {
            _ = try await kit.enqueueDuty(.chestRebin, in: handle, now: now)
            let rebin = try await kit.drainDuty(.chestRebin, in: handle, now: now)
            if rebin.jobsRun > 0 {
                log("mootx01 dream: chest re-bin — \(rebin.unitsPaid) room(s) re-binned, "
                    + "\(rebin.remainingDebt) remaining")
            }
        }
        try await Self.runDreamStage("anomaly sweep", refusing: .anomalySweep, log: log) {
            _ = try await kit.enqueueDuty(.anomalySweep, in: handle, now: now)
            let sweep = try await kit.drainDuty(.anomalySweep, in: handle, now: now)
            if sweep.jobsRun > 0 {
                log("mootx01 dream: anomaly sweep — \(sweep.unitsPaid) container(s) scored, "
                    + "\(sweep.remainingDebt) remaining")
            }
        }
        // One PPMI wing-lexicon batch and one NMF room-topics batch, after the
        // sweep so they read settled containers.
        for kind in [DutyKind.wingLexicon, .roomTopics] {
            try await Self.runDreamStage(kind.rawValue, refusing: kind, log: log) {
                _ = try await kit.enqueueDuty(kind, in: handle, now: now)
                let batch = try await kit.drainDuty(kind, in: handle, now: now)
                if batch.jobsRun > 0 {
                    log("mootx01 dream: \(kind.rawValue) — \(batch.unitsPaid) paid, \(batch.remainingDebt) remaining")
                }
            }
        }
        // Span debt, last: the same call the resident's dreaming duty makes, so
        // `dream` plus drain status settles an estate whose drawers still owe
        // spans. The duty attempts encoder activation itself when none is
        // registered; with no model it is a clean 0.
        try await Self.runDreamStage("span encode", refusing: .spanEncode, log: log) {
            _ = try await kit.enqueueDuty(.spanEncode, in: handle, now: now)
            let encoded = try await kit.drainDuty(.spanEncode, in: handle, now: now).unitsPaid
            if encoded > 0 {
                log("mootx01 dream: span encode — \(encoded) drawer(s) encoded")
            }
        }
    }
}

#endif
