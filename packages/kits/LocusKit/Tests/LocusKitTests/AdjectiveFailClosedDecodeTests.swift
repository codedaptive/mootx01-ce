import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

// Fail-closed decode of the adjective axes.
//
// A raw value on a 6-bit adjective field that is not a declared case decodes
// to the safest case of its axis, never to the neutral baseline:
//   state        -> .rejected   (raw 32, cluster C: the row is not currently believed)
//   trust        -> .ambient    (raw 6)
//   sensitivity  -> .secret     (raw 48, the most restricted tier)
// A declared raw decodes to itself. Exportability is outside this file.
//
// Trust orders by raw value (`Trust: Comparable`), so `.ambient` (6) compares
// above `.canonical` (3). The S-1 gate at `Estate.mutate(.accept)` therefore
// admits trust raws 3, 4 and 5 by their raw value, and refuses captures, the
// `.ambient` raw and every undeclared raw; the accept test at the end of this
// file guards that set.

@Suite("Adjective axes fail closed on undeclared raws", .scratchDirectory)
struct AdjectiveFailClosedDecodeTests {

    /// Declared raw values per axis, as in `Sources/LocusKit/Adjectives.swift` (state), `Trust.swift` and `AdjectiveSensitivity.swift`.
    private enum Declared {
        static let state: Set<Int64> = [0, 1, 2, 3, 16, 17, 18, 19, 32, 33]
        static let trust: Set<Int64> = [0, 1, 2, 3, 4, 5, 6]
        static let sensitivity: Set<Int64> = [0, 16, 32, 48]
    }

    /// The fail-closed raw each axis decodes an undeclared value to.
    private enum Fallback {
        static let state: Int64 = 32        // .rejected
        static let trust: Int64 = 6         // .ambient
        static let sensitivity: Int64 = 48  // .secret
    }

    /// Bit offsets of the three axes in `adjectiveBitmap`.
    private enum Shift {
        static let state = 0
        static let sensitivity = 6
        static let trust = 18
    }

    private let filedAt = Date(timeIntervalSince1970: 1_790_000_000)

    private func drawer(_ adjectiveBitmap: Int64) -> Drawer {
        Drawer(content: "fail-closed decode", parentNodeId: "test-parent", addedBy: "test-agent",
               filedAt: filedAt, embeddingModelID: "minilm-v6", adjectiveBitmap: adjectiveBitmap)
    }

    private func fact(_ adjectiveBitmap: Int64) -> KGFact {
        KGFact(subject: "s", predicate: "p", object: "o", sourceDrawerID: "d",
               adjectiveBitmap: adjectiveBitmap, filedAt: filedAt)
    }

    private func tunnel(_ adjectiveBitmap: Int64) -> Tunnel {
        Tunnel(id: "t", sourceWing: "w", sourceRoom: "r", targetWing: "w", targetRoom: "r2",
               label: "references", adjectiveBitmap: adjectiveBitmap, addedBy: "test-agent",
               filedAt: filedAt)
    }

    private func proposal(_ adjectiveBitmap: Int64) -> Proposal {
        Proposal(id: "p", targetRowID: "d", latticeAnchor: .udc("547"),
                 adjectiveBitmap: adjectiveBitmap, filedAt: filedAt)
    }

    // MARK: - Vector 1: full-table parity on Drawer, one test per axis

    @Test("Drawer.state: every raw 0...63 decodes to itself when declared, and to .rejected (raw 32) when not")
    func drawerStateFullTable() {
        var mismatches: [String] = []
        for raw in Int64(0)...63 {
            let decoded = drawer(raw << Shift.state).state.rawValue
            let expected = Declared.state.contains(raw) ? raw : Fallback.state
            if Int64(decoded) != expected {
                mismatches.append("raw \(raw) -> raw \(decoded), expected \(expected)")
            }
        }
        #expect(mismatches.isEmpty, "state: \(mismatches.count) raws decode wrong: \(mismatches.joined(separator: "; "))")
    }

    @Test("Drawer.trust: every raw 0...63 decodes to itself when declared, and to .ambient (raw 6) when not")
    func drawerTrustFullTable() {
        var mismatches: [String] = []
        for raw in Int64(0)...63 {
            let decoded = drawer(raw << Shift.trust).trust.rawValue
            let expected = Declared.trust.contains(raw) ? raw : Fallback.trust
            if Int64(decoded) != expected {
                mismatches.append("raw \(raw) -> raw \(decoded), expected \(expected)")
            }
        }
        #expect(mismatches.isEmpty, "trust: \(mismatches.count) raws decode wrong: \(mismatches.joined(separator: "; "))")
    }

    @Test("Drawer.adjectiveSensitivity: every raw 0...63 decodes to itself when declared, and to .secret (raw 48) when not")
    func drawerSensitivityFullTable() {
        var mismatches: [String] = []
        for raw in Int64(0)...63 {
            let decoded = drawer(raw << Shift.sensitivity).adjectiveSensitivity.rawValue
            let expected = Declared.sensitivity.contains(raw) ? raw : Fallback.sensitivity
            if Int64(decoded) != expected {
                mismatches.append("raw \(raw) -> raw \(decoded), expected \(expected)")
            }
        }
        #expect(mismatches.isEmpty, "sensitivity: \(mismatches.count) raws decode wrong: \(mismatches.joined(separator: "; "))")
    }

    // MARK: - Vector 2: named reserved raws on Drawer

    @Test("Drawer: named reserved raws fail closed on state, trust and sensitivity")
    func drawerNamedReservedRaws() {
        #expect(drawer(4 << Shift.state).state == .rejected, "state raw 4")
        #expect(drawer(63 << Shift.state).state == .rejected, "state raw 63")
        #expect(drawer(7 << Shift.trust).trust == .ambient, "trust raw 7")
        #expect(drawer(63 << Shift.trust).trust == .ambient, "trust raw 63")
        #expect(drawer(1 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 1")
        #expect(drawer(40 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 40")
        #expect(drawer(63 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 63")
    }

    // MARK: - Vector 3: the same named raws through KGFact, Tunnel and Proposal

    @Test("KGFact: named reserved raws fail closed on state, trust and sensitivity")
    func kgFactNamedReservedRaws() {
        #expect(fact(4 << Shift.state).state == .rejected, "state raw 4")
        #expect(fact(63 << Shift.state).state == .rejected, "state raw 63")
        #expect(fact(7 << Shift.trust).trust == .ambient, "trust raw 7")
        #expect(fact(63 << Shift.trust).trust == .ambient, "trust raw 63")
        #expect(fact(1 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 1")
        #expect(fact(40 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 40")
        #expect(fact(63 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 63")
    }

    @Test("Tunnel: named reserved sensitivity raws fail closed to .secret")
    func tunnelNamedReservedSensitivityRaws() {
        #expect(tunnel(1 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 1")
        #expect(tunnel(40 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 40")
        #expect(tunnel(63 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 63")
    }

    @Test("Proposal: named reserved raws fail closed on state and sensitivity")
    func proposalNamedReservedRaws() {
        #expect(proposal(4 << Shift.state).state == .rejected, "state raw 4")
        #expect(proposal(63 << Shift.state).state == .rejected, "state raw 63")
        #expect(proposal(1 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 1")
        #expect(proposal(40 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 40")
        #expect(proposal(63 << Shift.sensitivity).adjectiveSensitivity == .secret, "sensitivity raw 63")
    }

    // MARK: - Vector 4: the downward sensitivity accessor is never less strict than read-up

    @Test("Drawer.adjectiveSensitivity is never less strict than adjectiveSensitivityReadUp, for every raw 0...63")
    func downwardSensitivityIsNeverLessStrictThanReadUp() {
        var violations: [String] = []
        for raw in Int64(0)...63 {
            let row = drawer(raw << Shift.sensitivity)
            if row.adjectiveSensitivity.rawValue < row.adjectiveSensitivityReadUp.rawValue {
                violations.append("raw \(raw): downward \(row.adjectiveSensitivity), read-up \(row.adjectiveSensitivityReadUp)")
            }
        }
        #expect(violations.isEmpty, "\(violations.count) raws read less strictly downward: \(violations.joined(separator: "; "))")
    }

    // MARK: - Vector 5: S-1 accept gate admits only trust raws 3, 4 and 5

    /// The S-1 floor for `accept` (cookbook §9.5, §2.6). A trust raw is admitted
    /// only when it is `.canonical` (3), `.derived` (4) or `.proposed` (5).
    /// Captures (0-2), `.ambient` (6) and every undeclared raw (7-63) are refused.
    /// Raw 6 decodes to `.ambient`, which orders above `.canonical`, so a floor
    /// written as `trust >= .canonical` on the decoded value would admit it. The
    /// admitted set is therefore spelled out by raw, not derived by comparison.
    private enum AcceptFloor {
        static let admitted: Set<Int64> = [3, 4, 5]
        static let refusalMessage =
            "accept: S-1 requires trust canonical, derived or proposed (current trust is a capture, ambient or undeclared)"
    }

    // slow: 64 cases, each an Estate.create on a fresh SQLite file (DrawerStore schema, manifest, container fingerprints, root node), one capture, one row write and one gated accept.
    @Test("accept admits trust raws 3, 4 and 5 only; every other raw 0...63 is refused with the S-1 message, and a refused row stays byte-identical",
          arguments: (0...63).map { Int64($0) })
    func acceptAdmitsOnlyCanonicalDerivedProposed(_ raw: Int64) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await Estate.create(storage: storage,
                                             owner: OwnerCredentials(ownerIdentifier: "s1-owner"),
                                             now: filedAt)
        let captured = try await estate.capture(CaptureFrame(
            content: "accept trust raw \(raw)",
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v6"
        ), now: filedAt)
        // Replace only bits 18-23 with the raw under test; every other bit is kept.
        let current = try #require(try await estate._peekDrawer(id: captured.id)).adjectiveBitmap
        let withTrust = (current & ~(Int64(63) << Shift.trust)) | (raw << Shift.trust)
        _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(withTrust)],
            where: .eq(Column(table: "drawers", name: "id"), .text(captured.id)))
        let before = try #require(try await estate._peekDrawer(id: captured.id))
        #expect(before.adjectiveBitmap >> Shift.trust & 63 == raw, "trust raw \(raw): the raw is stored")
        #expect(before.state == .active, "trust raw \(raw): the row is active before accept")

        if AcceptFloor.admitted.contains(raw) {
            try await estate.mutate(rowID: captured.id, kind: .accept, now: filedAt)
            #expect(try #require(try await estate._peekDrawer(id: captured.id)).state == .accepted,
                    "trust raw \(raw): admitted, so the row is accepted")
            return
        }

        let thrown = await #expect(throws: LocusKitError.self) {
            try await estate.mutate(rowID: captured.id, kind: .accept, now: filedAt)
        }
        if case .invalidContent(let message)? = thrown {
            #expect(message == AcceptFloor.refusalMessage, "trust raw \(raw): the exact S-1 refusal message")
        } else {
            Issue.record("trust raw \(raw): expected LocusKitError.invalidContent, got \(String(describing: thrown))")
        }
        #expect(try #require(try await estate._peekDrawer(id: captured.id)) == before,
                "trust raw \(raw): a refused accept leaves the row byte-identical")
    }
}
