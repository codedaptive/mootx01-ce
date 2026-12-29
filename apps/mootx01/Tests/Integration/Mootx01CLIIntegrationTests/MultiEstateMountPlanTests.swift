// MultiEstateMountPlanTests.swift
//
// The serve mount plan carries resolved `--mount` names and applies recorded mounts
// when `--db` selects the active estate (MOOTX01_CLI_SPEC § 5.17). Swift port.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import Mootx01TestSupport
@testable import mootx01

// MARK: - The mount set carries the resolved name

/// A `--mount` value passes refusal 3 as the name `EstateCatalog.EstateSelector` parses from
/// it (`alpha/` parses to `alpha`). The plan must carry that parsed name into the set, its
/// provenance and its record lookup, so the value mounts the registered estate it named and a
/// value that names the served estate is dropped silently, as the bare name is. Pure catalog
/// work: no estate opens.
@Suite("MultiEstateMount: the plan carries the name a --mount value resolved to", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountPlanTests {

    /// The plan, as `name recorded flagged` strings, and the platform-log entries it wrote.
    static func plan(_ flagged: [String], in scratch: MultiEstateMountScratch) throws
        -> (mounts: [String], log: [ServeMounts.PlatformLogEntry]) {
        let recorder = PlatformLogRecorder()
        let planned = try ServeMounts.$platformLogSink.withValue({ recorder.record($0) }) {
            try ServeMounts.plan(
                selected: try scratch.load(), db: nil, flagged: flagged,
                inMemory: false, http: true, frozen: false)
        }
        return (planned.map { "\($0.record.name) recorded=\($0.recorded) flagged=\($0.flagged)" },
                recorder.value)
    }

    @Test("recorded mounts apply when --db selects the active record", arguments: [
        ("default", "name", ["alpha recorded=true flagged=false"]),
        ("default", "registered path", ["alpha recorded=true flagged=false"]),
        ("beta", "name", [String]()),
        ("default", "transient path", [String]()),
    ])
    func dbSelectingTheActiveRecordAppliesRecordedMounts(name: String, selector: String, expected: [String]) throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("alpha")
        let db: String
        switch selector {
        case "registered path": db = try scratch.directoryPath(of: name)
        case "transient path": db = scratch.root.appendingPathComponent("fresh/default").path
        default: db = name
        }
        let planned = try ServeMounts.plan(
            selected: try EstateOpen.catalog(selecting: db), db: db, flagged: [],
            inMemory: false, http: true, frozen: false)
        let mounts = planned.map { "\($0.record.name) recorded=\($0.recorded) flagged=\($0.flagged)" }
        #expect(mounts == expected)
    }

    @Test("`--mount alpha/` mounts alpha as a --mount-only mount, and nothing is skipped")
    func trailingSeparatorMountsTheRegisteredName() throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let (mounts, log) = try Self.plan(["alpha/"], in: scratch)
        #expect(mounts == ["alpha recorded=false flagged=true"], "the plan was \(mounts)")
        #expect(log.isEmpty, "no mount is skipped: \(log)")
    }

    @Test("`--mount alpha/` on a recorded alpha is one mount, recorded and flagged")
    func trailingSeparatorOnARecordedMountKeepsBothProvenances() throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("alpha")
        let (mounts, log) = try Self.plan(["alpha/"], in: scratch)
        #expect(mounts == ["alpha recorded=true flagged=true"], "the plan was \(mounts)")
        #expect(log.isEmpty, "no mount is skipped: \(log)")
    }

    @Test("`--mount <served>/` is dropped silently, as the bare served name is")
    func trailingSeparatorOnTheServedEstateIsDroppedSilently() throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let (mounts, log) = try Self.plan(["default/"], in: scratch)
        #expect(mounts.isEmpty, "the served estate is never a mount; the plan was \(mounts)")
        #expect(log.isEmpty, "a name-level duplicate is not reported: \(log)")
    }
}
#endif
