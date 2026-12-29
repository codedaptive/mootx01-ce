import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

/// Store-level contract for the batch contradiction filer (LOCUSKIT_SPEC § 5).
/// Storage tests run on SQLite and InMemory; g6 compares values without a backend,
/// and the Estate variant runs on SQLite. Rust's g1-g9 twins are in
/// `rust/tests/atomic_conflict_proposal_batch_tests.rs`; its refusal-default gate is Rust-only.
/// Every batch takes one `now`; created tunnels carry that clock, while replays keep theirs.
@Suite("AtomicConflictProposalBatchTests", .scratchDirectory)
struct AtomicConflictProposalBatchTests {

    enum Backend: CaseIterable {
        case sqlite
        case inMemory
    }

    /// The fixture drawers' filing time and the base for the batch clock.
    static let base = Date(timeIntervalSince1970: 1_700_000_000)

    /// The clock every filing in these tests runs at.
    static let filedNow = base.addingTimeInterval(1)

    /// Four drawers in one room: pair P1 is (a, b) and pair P2 is (c, d).
    struct Fixture {
        let store: DrawerStore
        let storage: any Storage
        let a: Drawer
        let b: Drawer
        let c: Drawer
        let d: Drawer
    }

    /// One answer reduced to its case. A comparison then reads the outcome and not the
    /// payload, so two fixtures with different tunnel ids still compare equal.
    enum Answer: Equatable {
        case created
        case existing
        case settled
        case stale(Int)
    }

    /// The four single-filer outcomes the one-element case must reproduce.
    enum Scenario: CaseIterable {
        case created
        case existing
        case settled
        case stale

        var expected: Answer {
            switch self {
            case .created: .created
            case .existing: .existing
            case .settled: .settled
            case .stale: .stale(0)
            }
        }
    }
}
