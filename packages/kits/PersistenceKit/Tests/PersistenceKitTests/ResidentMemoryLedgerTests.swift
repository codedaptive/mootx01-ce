// ResidentMemoryLedgerTests.swift
//
// Covers ResidentMemoryLedger: the one process-wide ledger with one shared cap
// for resident index memory (PERSISTENCEKIT_SPEC I-22a). The asserted literals
// are fixed, so a change to the ledger's arithmetic fails here.
//
// Every test builds its own ledger instance. Only `sharedDefaultsToQuarterOfRAM`
// reads `ResidentMemoryLedger.shared`, and it never configures or charges it,
// because the shared ledger is process-global and Swift Testing runs tests in
// parallel.

import Testing
import Foundation
import PersistenceKit

@Suite("ResidentMemoryLedger")
struct ResidentMemoryLedgerTests {

    /// 8 GiB, the same literal the ResidentIndexBudget tests use.
    private static let eightGiB: UInt64 = 8_589_934_592

    // MARK: - ceiling resolution

    @Test("the cap resolves from the budget once: systemFraction 0.25 of 8 GiB is 2 GiB")
    func ceilingFromSystemFraction() {
        let ledger = ResidentMemoryLedger(budget: .systemFraction(0.25), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.ceilingBytes == 2_147_483_648)
        #expect(ledger.reservedBytes == 0)
        #expect(ledger.refusalCount == 0)
    }

    @Test("unbounded and undetectable memory both mean no cap; every reserve is admitted")
    func noCapAdmitsEverything() {
        let unbounded = ResidentMemoryLedger(budget: .unbounded, physicalMemoryBytes: Self.eightGiB)
        let undetectable = ResidentMemoryLedger(budget: .systemFraction(0.25), physicalMemoryBytes: 0)
        for ledger in [unbounded, undetectable] {
            #expect(ledger.ceilingBytes == nil)
            #expect(ledger.reserve(owner: "a", key: "m", bytes: Int.max))
            #expect(ledger.reserve(owner: "b", key: "m", bytes: Int.max))
            // Saturates instead of trapping on overflow.
            #expect(ledger.reservedBytes == Int.max)
            #expect(ledger.refusalCount == 0)
        }
    }

    @Test("the shared ledger defaults to systemFraction 0.25 of this host's RAM")
    func sharedDefaultsToQuarterOfRAM() {
        let expected = ResidentIndexBudget.systemFraction(0.25)
            .resolveCeiling(physicalMemoryBytes: ProcessInfo.processInfo.physicalMemory)
        #expect(ResidentMemoryLedger.shared.ceilingBytes == expected)
        #expect(ResidentMemoryLedger.shared === ResidentMemoryLedger.shared)
    }

    // MARK: - one shared cap

    @Test("reserves up to the cap are admitted; one byte past it is refused and counted")
    func refusesPastTheCap() {
        let ledger = ResidentMemoryLedger(budget: .bytes(1_000), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.reserve(owner: "estate-a", key: "model-1", bytes: 600))
        // Exactly at the cap is admitted: refusal is reserved + bytes > cap.
        #expect(ledger.reserve(owner: "estate-a", key: "model-2", bytes: 400))
        #expect(ledger.reservedBytes == 1_000)
        #expect(!ledger.reserve(owner: "estate-a", key: "model-3", bytes: 1))
        #expect(ledger.reservedBytes == 1_000)
        #expect(ledger.refusalCount == 1)
        // A zero-byte reserve never exceeds the cap.
        #expect(ledger.reserve(owner: "estate-a", key: "model-4", bytes: 0))
    }

    @Test("two owners draw from one cap: the second estate is refused what the first holds")
    func ownersShareOneCap() {
        let ledger = ResidentMemoryLedger(budget: .bytes(1_000), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.reserve(owner: "estate-a", key: "model", bytes: 700))
        #expect(!ledger.reserve(owner: "estate-b", key: "model", bytes: 400))
        #expect(ledger.reserve(owner: "estate-b", key: "model", bytes: 300))
        #expect(ledger.reservedBytes(owner: "estate-a") == 700)
        #expect(ledger.reservedBytes(owner: "estate-b") == 300)
        #expect(ledger.reservedBytes == 1_000)
        #expect(ledger.refusalCount == 1)
    }

    @Test("re-reserving a key replaces its charge; a refused re-reserve keeps the old one")
    func reReserveReplaces() {
        let ledger = ResidentMemoryLedger(budget: .bytes(1_000), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.reserve(owner: "a", key: "k", bytes: 600))
        // 900 replaces 600; the projected total is 900, not 1_500.
        #expect(ledger.reserve(owner: "a", key: "k", bytes: 900))
        #expect(ledger.reservedBytes == 900)
        #expect(!ledger.reserve(owner: "a", key: "k", bytes: 1_100))
        #expect(ledger.reservedBytes == 900)
        #expect(ledger.reservedBytes(owner: "a") == 900)
        #expect(ledger.refusalCount == 1)
    }

    @Test("a negative byte count charges zero, as the Rust u64 twin cannot hold one")
    func negativeBytesChargeZero() {
        let ledger = ResidentMemoryLedger(budget: .bytes(10), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.reserve(owner: "a", key: "k", bytes: -5))
        #expect(ledger.reservedBytes == 0)
    }

    // MARK: - release

    @Test("release credits one key; releaseAll credits every key of one owner only")
    func releaseCredits() {
        let ledger = ResidentMemoryLedger(budget: .bytes(1_000), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.reserve(owner: "a", key: "k1", bytes: 300))
        #expect(ledger.reserve(owner: "a", key: "k2", bytes: 200))
        #expect(ledger.reserve(owner: "b", key: "k1", bytes: 400))
        ledger.release(owner: "a", key: "k1")
        #expect(ledger.reservedBytes == 600)
        // Releasing an unknown key, or the same key twice, is a no-op.
        ledger.release(owner: "a", key: "k1")
        ledger.release(owner: "zz", key: "k1")
        #expect(ledger.reservedBytes == 600)
        ledger.releaseAll(owner: "a")
        #expect(ledger.reservedBytes(owner: "a") == 0)
        #expect(ledger.reservedBytes(owner: "b") == 400)
        #expect(ledger.reservedBytes == 400)
        // The freed bytes are available to another owner.
        #expect(ledger.reserve(owner: "c", key: "k", bytes: 600))
    }

    // MARK: - configure

    @Test("configure lowering the cap keeps live reservations and refuses new charges")
    func configureLowersCap() {
        let ledger = ResidentMemoryLedger(budget: .bytes(1_000), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.reserve(owner: "a", key: "k", bytes: 800))
        ledger.configure(budget: .bytes(500), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.ceilingBytes == 500)
        #expect(ledger.reservedBytes == 800)
        #expect(!ledger.reserve(owner: "b", key: "k", bytes: 1))
        ledger.release(owner: "a", key: "k")
        #expect(ledger.reserve(owner: "b", key: "k", bytes: 500))
        ledger.configure(budget: .systemFraction(0.25), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.ceilingBytes == 2_147_483_648)
    }

    @Test("over a lowered cap even a zero-byte charge is refused")
    func zeroByteRefusedOverLoweredCap() {
        let ledger = ResidentMemoryLedger(budget: .bytes(1_000), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.reserve(owner: "a", key: "k", bytes: 800))
        ledger.configure(budget: .bytes(500), physicalMemoryBytes: Self.eightGiB)
        #expect(!ledger.reserve(owner: "b", key: "k", bytes: 0))
        #expect(ledger.refusalCount == 1)
    }

    // MARK: - overflow and key equality

    @Test("a total that overflows exceeds even a maximal cap")
    func overflowIsRefused() {
        let ledger = ResidentMemoryLedger(budget: .bytes(Int.max), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.reserve(owner: "a", key: "k", bytes: Int.max))
        #expect(!ledger.reserve(owner: "b", key: "k", bytes: 1))
        #expect(ledger.reservedBytes == Int.max)
        #expect(ledger.refusalCount == 1)
    }

    @Test("other charges that overflow refuse even a zero-byte charge at a maximal cap")
    func overflowingOthersRefuseZeroBytes() {
        let ledger = ResidentMemoryLedger(budget: .unbounded, physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.reserve(owner: "a", key: "k", bytes: Int.max))
        #expect(ledger.reserve(owner: "b", key: "k", bytes: Int.max))
        ledger.configure(budget: .bytes(Int.max), physicalMemoryBytes: Self.eightGiB)
        #expect(!ledger.reserve(owner: "c", key: "k", bytes: 0))
        #expect(ledger.refusalCount == 1)
    }

    @Test("owners compare by UTF-8 bytes: NFC and NFD spellings are two owners")
    func ownersCompareByBytes() {
        let ledger = ResidentMemoryLedger(budget: .bytes(1_000), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.reserve(owner: "caf\u{E9}", key: "k", bytes: 600))
        #expect(!ledger.reserve(owner: "cafe\u{301}", key: "k", bytes: 600))
        #expect(ledger.reservedBytes(owner: "cafe\u{301}") == 0)
        #expect(ledger.reservedBytes(owner: "caf\u{E9}") == 600)
        ledger.releaseAll(owner: "cafe\u{301}")
        #expect(ledger.reservedBytes == 600)
    }

    // MARK: - concurrency

    @Test("concurrent reserves never admit past the cap")
    func concurrentReservesHoldTheCap() async {
        let ledger = ResidentMemoryLedger(budget: .bytes(100), physicalMemoryBytes: Self.eightGiB)
        let admitted = await withTaskGroup(of: Bool.self) { group in
            for i in 0..<1_000 {
                group.addTask { ledger.reserve(owner: "o\(i % 7)", key: "k\(i)", bytes: 1) }
            }
            var count = 0
            for await ok in group where ok { count += 1 }
            return count
        }
        #expect(admitted == 100)
        #expect(ledger.reservedBytes == 100)
        #expect(ledger.refusalCount == 900)
    }
}
