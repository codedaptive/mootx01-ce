// EstateHostTests+ResidentDaemon.swift: T10 runResidentDaemon serves, skips and refusals, with their probes
// (see EstateHostTests.swift).

import Foundation
import Testing
import AriaMCP
import AriaResidentTestSupport
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Synchronization
@testable import AriaResident

extension EstateHostTests {

    @Test("T10 runResidentDaemon serves on when a mount's host cannot start",
          .timeLimit(.minutes(1)))
    func t10DaemonServesWithoutAFailedMount() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let mounted = try await openHostEstate(in: kit)
        let dispatcher = makeDispatcher(kit, defaultHandle)
        let served = EstateHostServeProbe()
        let marker = EstatePIDMarker(url: missingDirectoryMarkerURL(), contents: "4242\n")

        do {
            try await AriaResident.runResidentDaemon(
                dispatcher: dispatcher, kit: kit, handle: defaultHandle,
                config: residentConfig(),
                now: Date(timeIntervalSince1970: 1_700_000_000),
                connectionSecret: nil,
                mounts: [EstateMount(handle: mounted, marker: marker)],
                serve: { roster in await served.mark(roster) })
        } catch {
            Issue.record("the serve must run without the failed mount, but runResidentDaemon threw \(error)")
        }
        let daemonServed = await served.ran
        #expect(daemonServed, "the serve closure must run although the mount's host did not start")
        // The serve is handed the roster the built-in server would list: the
        // default host first, then the mount, whose host failed to start and so
        // reads as not running. A closure handed nothing, or a roster without the
        // failed mount, fails here.
        let seen = await served.seenRoster
        #expect(seen.map { $0.handle.estateUUID } == [defaultHandle.estateUUID, mounted.estateUUID])
        #expect(seen.last?.dutyState != .running)
        let mountOpen = try await isOpen(kit, mounted)
        #expect(!mountOpen, "the failed mount's host must have closed its estate")
        let defaultOpen = try await isOpen(kit, defaultHandle)
        #expect(defaultOpen, "the default estate is caller-owned and must stay open")
    }

    @Test("T10 a quoted or spaced keyword password reaches neither the skip line nor the mount-skip reporter",
          .timeLimit(.minutes(1)))
    func t10KeywordPasswordRedactedInSkipLineAndReporter() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let quoted = "host=h password='ab cd' dbname=x"
        let spaced = "host=h password = secret dbname=x"
        let mounts = [
            EstateMount(handle: defaultHandle, marker: nil, provenance: .commandLine(argument: quoted, position: 1)),
            EstateMount(handle: defaultHandle, marker: nil, provenance: .commandLine(argument: spaced, position: 2)),
        ]
        let served = servedOnce(defaultHandle.estateUUID)
        // Both arguments keep only their text through the first `=`; the
        // position tells the two masked arguments apart.
        let expected = [
            "mootx01 serve: mount '#1 host=***' skipped: \(served); remove `--mount #1 host=***` from the command.",
            "mootx01 serve: mount '#2 host=***' skipped: \(served); remove `--mount #2 host=***` from the command.",
        ]
        // Each secret fragment, including `cd'`, the tail a value ended at the
        // first whitespace would leave unmasked inside the quotes.
        let secrets = ["ab cd", "cd'", "secret"]

        let admission = try AriaResident.admitMounts(mounts, defaultHandle: defaultHandle, frozen: false)
        #expect(admission.skipped.map(\.message) == expected)
        for message in admission.skipped.map(\.message) {
            for secret in secrets { #expect(!message.contains(secret)) }
        }

        let dispatcher = makeDispatcher(kit, defaultHandle)
        let probe = EstateHostServeProbe()
        let reported = MountSkipLineRecorder()
        try await AriaResident.runResidentDaemon(
            dispatcher: dispatcher, kit: kit, handle: defaultHandle,
            config: residentConfig(),
            now: Date(timeIntervalSince1970: 1_700_000_000),
            connectionSecret: nil,
            mounts: mounts,
            serve: { roster in await probe.mark(roster) },
            mountSkipReporter: { line in reported.append(line) })

        let daemonServed = await probe.ran
        #expect(daemonServed)
        #expect(reported.lines == expected)
        for line in reported.lines {
            for secret in secrets { #expect(!line.contains(secret)) }
        }
    }

    @Test("T10 runResidentDaemon hands each skipped mount's stderr line to the mount-skip reporter",
          .timeLimit(.minutes(1)))
    func t10DaemonReportsSkipToReporter() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let mounted = try await openHostEstate(in: kit)
        let dispatcher = makeDispatcher(kit, defaultHandle)
        let served = EstateHostServeProbe()
        let reported = MountSkipLineRecorder()

        try await AriaResident.runResidentDaemon(
            dispatcher: dispatcher, kit: kit, handle: defaultHandle,
            config: residentConfig(),
            now: Date(timeIntervalSince1970: 1_700_000_000),
            connectionSecret: nil,
            mounts: [EstateMount(handle: defaultHandle, marker: nil,
                                 provenance: .recorded(name: "home-copy")),
                     EstateMount(handle: mounted, marker: nil,
                                 provenance: .recorded(name: "alpha"))],
            serve: { roster in await served.mark(roster) },
            mountSkipReporter: { line in reported.append(line) })

        let daemonServed = await served.ran
        #expect(daemonServed)
        #expect(reported.lines
            == ["mootx01 serve: mount 'home-copy' skipped: \(servedOnce(defaultHandle.estateUUID)); run `mootx01 db unmount home-copy`."])
    }

    @Test("T10 runResidentDaemon hands a recorded-and-command-line skip line to the mount-skip reporter",
          .timeLimit(.minutes(1)))
    func t10DaemonReportsRecordedAndCommandLineSkipToReporter() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let dispatcher = makeDispatcher(kit, defaultHandle)
        let served = EstateHostServeProbe()
        let reported = MountSkipLineRecorder()

        try await AriaResident.runResidentDaemon(
            dispatcher: dispatcher, kit: kit, handle: defaultHandle,
            config: residentConfig(),
            now: Date(timeIntervalSince1970: 1_700_000_000),
            connectionSecret: nil,
            mounts: [EstateMount(handle: defaultHandle, marker: nil,
                                 provenance: .recordedAndCommandLine(name: "alpha",
                                                                     argument: "host=h password=x",
                                                                     position: 2))],
            serve: { roster in await served.mark(roster) },
            mountSkipReporter: { line in reported.append(line) })

        let daemonServed = await served.ran
        #expect(daemonServed)
        #expect(reported.lines
            == ["mootx01 serve: mount 'alpha' skipped: \(servedOnce(defaultHandle.estateUUID)); run `mootx01 db unmount alpha` and remove `--mount #2 host=***` from the command."])
    }

    @Test("T10 runResidentDaemon reports nothing to the mount-skip reporter when the posture refuses the mounts",
          .timeLimit(.minutes(1)))
    func t10DaemonFrozenReportsNoSkip() async throws {
        // The composition holds a repeat of the default, which a live posture
        // would skip and report; frozen refuses the whole serve first, so the
        // reporter is never called.
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let frozen = EstatePosture.resolve(frozenFlag: true, environment: [:])
        let dispatcher = makeDispatcher(kit, defaultHandle, posture: frozen)
        let served = EstateHostServeProbe()
        let reported = MountSkipLineRecorder()

        await expectRefusedAsync(.mountsRefusedFrozen) {
            try await AriaResident.runResidentDaemon(
                dispatcher: dispatcher, kit: kit, handle: defaultHandle,
                config: residentConfig(),
                now: Date(timeIntervalSince1970: 1_700_000_000),
                connectionSecret: nil,
                mounts: [EstateMount(handle: defaultHandle, marker: nil,
                                     provenance: .recorded(name: "home-copy"))],
                serve: { _ in await served.mark() },
                mountSkipReporter: { line in reported.append(line) })
        }
        let daemonServed = await served.ran
        #expect(daemonServed == false)
        #expect(reported.lines.isEmpty)
    }

    @Test("T10 runResidentDaemon skips a mount that repeats the default and serves the rest",
          .timeLimit(.minutes(1)))
    func t10DaemonSkipsDuplicateAndServesTheRest() async throws {
        // Driven through the daemon's entry alone, with unnamed mounts and no
        // admission types: a refusal of the repeated estate fails it on the throw
        // and on the serve closure that never ran. The skip line's text, which
        // names the mount, is held by the admitMounts tests.
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let mounted = try await openHostEstate(in: kit)
        let dispatcher = makeDispatcher(kit, defaultHandle)
        let served = EstateHostServeProbe()

        do {
            try await AriaResident.runResidentDaemon(
                dispatcher: dispatcher, kit: kit, handle: defaultHandle,
                config: residentConfig(),
                now: Date(timeIntervalSince1970: 1_700_000_000),
                connectionSecret: nil,
                mounts: [EstateMount(handle: defaultHandle, marker: nil),
                         EstateMount(handle: mounted, marker: nil)],
                serve: { roster in
                    let mountOpen: Bool
                    do {
                        _ = try await kit.preferenceTable(for: mounted)
                        mountOpen = true
                    } catch {
                        mountOpen = false
                    }
                    await served.mark(roster, mountOpenWhileServing: mountOpen)
                })
        } catch {
            Issue.record("the serve must skip the duplicate and run, but runResidentDaemon threw \(error)")
        }
        let daemonServed = await served.ran
        #expect(daemonServed, "the serve closure must run with the duplicate skipped")
        // The roster holds the default and the distinct mount only: the skipped
        // duplicate gets no host.
        let seen = await served.seenRoster
        #expect(seen.map { $0.handle.estateUUID } == [defaultHandle.estateUUID, mounted.estateUUID])
        let mountOpenWhileServing = await served.mountOpenWhileServing
        #expect(mountOpenWhileServing == true, "the distinct mount must be open while the serve runs")
        // The duplicate shares the default's handle; had it been given a
        // host-owned host, that host's stop would have closed the default.
        let stillOpen = try await isOpen(kit, defaultHandle)
        #expect(stillOpen, "the default estate must stay open after the skipped duplicate")
        // The distinct mount's host owns its estate and closes it on stop.
        let mountOpenAfterStop = try await isOpen(kit, mounted)
        #expect(!mountOpenAfterStop, "the mount host's stop must close the mounted estate")
    }

    @Test("T10 runResidentDaemon refuses a mount under the frozen posture before starting anything",
          .timeLimit(.minutes(1)))
    func t10DaemonRefusesFrozenBeforeStarting() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let mounted = try await openHostEstate(in: kit)
        let frozen = EstatePosture.resolve(frozenFlag: true, environment: [:])
        let dispatcher = makeDispatcher(kit, defaultHandle, posture: frozen)
        let served = EstateHostServeProbe()

        await expectRefusedAsync(.mountsRefusedFrozen) {
            try await AriaResident.runResidentDaemon(
                dispatcher: dispatcher, kit: kit, handle: defaultHandle,
                config: residentConfig(),
                now: Date(timeIntervalSince1970: 1_700_000_000),
                connectionSecret: nil,
                mounts: [EstateMount(handle: mounted, marker: nil)],
                serve: { _ in await served.mark() })
        }
        let daemonServed = await served.ran
        #expect(daemonServed == false)
        let stillOpen = try await isOpen(kit, defaultHandle)
        #expect(stillOpen)
    }
}

// MARK: - Probes shared between a test body and the host's worker

/// Records whether the daemon's serve closure ran. A refused composition must
/// leave it false.
private actor EstateHostServeProbe {
    private var served = false
    private var roster: [EstateHostStatus] = []

    var ran: Bool { served }

    /// The roster the serve closure was handed; empty until it ran.
    var seenRoster: [EstateHostStatus] { roster }

    /// Whether the serve closure found a mount's estate open; nil when the
    /// closure did not check one.
    private(set) var mountOpenWhileServing: Bool?

    func mark(_ received: [EstateHostStatus] = [], mountOpenWhileServing: Bool? = nil) {
        served = true
        roster = received
        self.mountOpenWhileServing = mountOpenWhileServing
    }
}

/// Records every line handed to `runResidentDaemon`'s mount-skip reporter, in
/// call order. The reporter is synchronous, so a lock, not an actor, guards it.
private final class MountSkipLineRecorder: Sendable {
    private let buffer = Mutex<[String]>([])
    func append(_ line: String) { buffer.withLock { $0.append(line) } }
    var lines: [String] { buffer.withLock { $0 } }
}
