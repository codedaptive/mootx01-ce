// EstateHostTests+MountAdmission.swift: T10 admitMounts skips, refusals and connection-password redaction
// (see EstateHostTests.swift).

import Foundation
import Testing
import AriaMCP
import AriaResidentTestSupport
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaResident

extension EstateHostTests {

    // MARK: - T10 mount admission: skips and whole-serve refusals

    // A mount that repeats the default estate or an earlier
    // admitted mount is skipped (first occurrence wins) and reported on one
    // stderr line; the other mounts are admitted. The posture refusals stay fatal
    // for the serve. The line is one format per port:
    //   mootx01 serve: mount '<name>' skipped: <message><action>.
    // <message> is the Rust coordinator's refusal text, with the UUID in
    // lowercase hyphenated form as Rust's `Uuid` displays it. <name> and <action>
    // come from the mount's provenance: a recorded mount names the unmount
    // command, a `--mount` argument names the flag to remove (its connection
    // password redacted), and a mount with no provenance is named by its UUID and
    // carries no action.

    @Test("T10 admitMounts skips a recorded mount that repeats the default estate and admits the rest",
          .timeLimit(.minutes(1)))
    func t10DuplicateOfDefaultSkipped() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let mounted = try await openHostEstate(in: kit)
        let admission = try AriaResident.admitMounts(
            [EstateMount(handle: defaultHandle, marker: nil, provenance: .recorded(name: "home-copy")),
             EstateMount(handle: mounted, marker: nil, provenance: .recorded(name: "alpha"))],
            defaultHandle: defaultHandle, frozen: false)

        #expect(admission.admitted.map { $0.handle.estateUUID } == [mounted.estateUUID])
        try #require(admission.skipped.count == 1)
        let skip = admission.skipped[0]
        #expect(skip.estateUUID == defaultHandle.estateUUID)
        #expect(skip.reason == .defaultEstate)
        #expect(skip.message
            == "mootx01 serve: mount 'home-copy' skipped: \(servedOnce(defaultHandle.estateUUID)); run `mootx01 db unmount home-copy`.")
    }

    @Test("T10 admitMounts skips the later of two mounts that name the same estate, per provenance",
          .timeLimit(.minutes(1)))
    func t10DuplicateBetweenMountsSkipped() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let mounted = try await openHostEstate(in: kit)
        let other = try await openHostEstate(in: kit)
        // The first repeat came from the first `--mount`, `beta`; the second
        // carries no provenance, so its name is the UUID and it has no action.
        let admission = try AriaResident.admitMounts(
            [EstateMount(handle: mounted, marker: nil, provenance: .recorded(name: "alpha")),
             EstateMount(handle: mounted, marker: nil, provenance: .commandLine(argument: "beta", position: 1)),
             EstateMount(handle: other, marker: nil, provenance: .commandLine(argument: "gamma", position: 2)),
             EstateMount(handle: other, marker: nil)],
            defaultHandle: defaultHandle, frozen: false)

        #expect(admission.admitted.map { $0.handle.estateUUID } == [mounted.estateUUID, other.estateUUID])
        #expect(admission.admitted.map(\.provenance)
            == [.recorded(name: "alpha"), .commandLine(argument: "gamma", position: 2)])
        try #require(admission.skipped.count == 2)
        let commandLine = admission.skipped[0]
        #expect(commandLine.estateUUID == mounted.estateUUID)
        #expect(commandLine.reason == .repeatsMount)
        #expect(commandLine.message
            == "mootx01 serve: mount '#1 beta' skipped: \(servedOnce(mounted.estateUUID)); remove `--mount #1 beta` from the command.")
        let unnamed = admission.skipped[1]
        let otherUUID = other.estateUUID.uuidString.lowercased()
        #expect(unnamed.estateUUID == other.estateUUID)
        #expect(unnamed.reason == .repeatsMount)
        #expect(unnamed.message
            == "mootx01 serve: mount '\(otherUUID)' skipped: \(servedOnce(other.estateUUID)).")
    }

    @Test("T10 a command-line mount's connection password is redacted in its name and its action",
          .timeLimit(.minutes(1)))
    func t10CommandLineSkipRedactsConnectionPassword() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let admission = try AriaResident.admitMounts(
            [EstateMount(handle: defaultHandle, marker: nil,
                         provenance: .commandLine(argument: "postgres://u:s3cret@h/db", position: 4))],
            defaultHandle: defaultHandle, frozen: false)

        try #require(admission.skipped.count == 1)
        let message = admission.skipped[0].message
        #expect(message
            == "mootx01 serve: mount '#4 postgres://***' skipped: \(servedOnce(defaultHandle.estateUUID)); remove `--mount #4 postgres://***` from the command.")
        #expect(!message.contains("s3cret"))
    }

    @Test("T10 a mount both recorded and given by --mount names the recorded name and both removals",
          .timeLimit(.minutes(1)))
    func t10RecordedAndCommandLineSkipNamesBothRemovals() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let admission = try AriaResident.admitMounts(
            [EstateMount(handle: defaultHandle, marker: nil,
                         provenance: .recordedAndCommandLine(name: "alpha", argument: "alpha", position: 3))],
            defaultHandle: defaultHandle, frozen: false)

        try #require(admission.skipped.count == 1)
        #expect(admission.skipped[0].reason == .defaultEstate)
        #expect(admission.skipped[0].message
            == "mootx01 serve: mount 'alpha' skipped: \(servedOnce(defaultHandle.estateUUID)); run `mootx01 db unmount alpha` and remove `--mount #3 alpha` from the command.")
    }

    @Test("T10 a recorded-and-command-line mount redacts the --mount argument but shows the recorded name",
          .timeLimit(.minutes(1)))
    func t10RecordedAndCommandLineSkipRedactsArgument() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let admission = try AriaResident.admitMounts(
            [EstateMount(handle: defaultHandle, marker: nil,
                         provenance: .recordedAndCommandLine(name: "alpha", argument: "host=h password=x", position: 5))],
            defaultHandle: defaultHandle, frozen: false)

        try #require(admission.skipped.count == 1)
        let message = admission.skipped[0].message
        #expect(message
            == "mootx01 serve: mount 'alpha' skipped: \(servedOnce(defaultHandle.estateUUID)); run `mootx01 db unmount alpha` and remove `--mount #5 host=***` from the command.")
        #expect(!message.contains("password=x"))
    }

    // Vectors 01-18 are numbered to match the Rust twin's
    // `redact_connection_password_vector_NN_*` tests in
    // `rust/tests/redact_connection_password_tests.rs`.
    @Test("T10 redactConnectionPassword keeps the text through its first `=` or `://` and masks the rest",
          arguments: [
            // 01
            ("postgres://u:s3cret@h/db", "postgres://***"),
            // 02: the rest is masked even when it holds no password.
            ("postgres://u@h/db", "postgres://***"),
            // 03: the first `=` is the `host` key's, so the password after it is masked.
            ("host=x password=s3cret user=y", "host=***"),
            // 04
            ("Password=abc;Host=z", "Password=***"),
            // 05: a plain catalog name has no marker and is shown as given.
            ("alpha", "alpha"),
            // 06
            ("host=h password='ab cd' dbname=x", "host=***"),
            // 07: `jdbc:` holds no `://`; the marker is the one after `postgresql`.
            ("jdbc:postgresql://u:pw@h/db", "jdbc:postgresql://***"),
            // 08: U+00A0 NO-BREAK SPACE is an ordinary scalar to the marker scan.
            ("host=h\u{00A0}password=s3cret", "host=***"),
            // 09: a percent-encoded query key is masked with the rest of the URL.
            ("postgres://h/db?pass%77ord=s3cret", "postgres://***"),
            // 10-11: the earlier of the two markers wins.
            ("a://b=c", "a://***"),
            ("x=y://z", "x=***"),
            // 12
            ("name-with-dash_1", "name-with-dash_1"),
            // 13: the mask is appended even when nothing follows the marker.
            ("password=", "password=***"),
            // 14: `sslpassword` is a keyword too; it follows the first `=`.
            ("host=h sslpassword=s3cret", "host=***"),
            // 15: the text before the first `=` is kept whatever it holds.
            ("/tmp/password=secret", "/tmp/password=***"),
            // 16: U+017F LATIN SMALL LETTER LONG S is kept; no key is matched.
            ("pa\u{017F}\u{017F}word=x", "pa\u{017F}\u{017F}word=***"),
            // 17
            ("host=h password=ab://cd", "host=***"),
            // 18
            ("postgres://h/db?password=s3cret@x", "postgres://***"),
          ])
    func t10RedactConnectionPassword(input: String, expected: String) {
        #expect(AriaResident.redactConnectionPassword(input) == expected)
    }

    @Test("T10 admitMounts refuses any mount under the frozen posture",
          .timeLimit(.minutes(1)))
    func t10FrozenWithMountsRefused() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let mounted = try await openHostEstate(in: kit)
        expectRefused(.mountsRefusedFrozen) {
            _ = try AriaResident.admitMounts(
                [EstateMount(handle: mounted, marker: nil)],
                defaultHandle: defaultHandle, frozen: true)
        }
    }

    @Test("T10 admitMounts refuses mounts when the posture cannot be read",
          .timeLimit(.minutes(1)))
    func t10UnreadablePostureWithMountsRefused() async throws {
        // frozen == nil is the community-only mode, where no posture is readable.
        // Mounts fail closed there: any mount is refused.
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let mounted = try await openHostEstate(in: kit)
        expectRefused(.mountsRefusedNoPosture) {
            _ = try AriaResident.admitMounts(
                [EstateMount(handle: mounted, marker: nil)],
                defaultHandle: defaultHandle, frozen: nil)
        }
    }

    @Test("T10 admitMounts admits distinct live mounts and an empty composition",
          .timeLimit(.minutes(1)))
    func t10AcceptsValidComposition() async throws {
        // Positive controls: the skips and refusals above must not come from an
        // admission that drops or refuses everything.
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let first = try await openHostEstate(in: kit)
        let second = try await openHostEstate(in: kit)
        let admission = try AriaResident.admitMounts(
            [EstateMount(handle: first, marker: nil),
             EstateMount(handle: second, marker: nil)],
            defaultHandle: defaultHandle, frozen: false)
        #expect(admission.admitted.map { $0.handle.estateUUID } == [first.estateUUID, second.estateUUID])
        #expect(admission.skipped.isEmpty)
        for frozen in [nil, true] as [Bool?] {
            let empty = try AriaResident.admitMounts([], defaultHandle: defaultHandle, frozen: frozen)
            #expect(empty.admitted.isEmpty)
            #expect(empty.skipped.isEmpty)
        }
    }

}
