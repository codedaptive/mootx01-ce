import Foundation
import Testing
import LocusKit
@testable import AriaMCP

@Suite("Sensitivity grant IDs")
struct SensitivityGrantLedgerGrantIDTests {
    private var utcCalendar: Calendar {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = TimeZone(secondsFromGMT: 0)!
        return calendar
    }

    @Test func grantLedgerMintsOneGrantIDPerGrant() async throws {
        let now = Date(timeIntervalSince1970: 1_783_179_600)
        let ledger = SensitivityGrantLedger()
        await ledger.grantRestricted(now: now, calendar: utcCalendar)
        let firstRestricted = try #require(await ledger.liveGrant(now: now))
        await ledger.grantRestricted(now: now, calendar: utcCalendar)
        let secondRestricted = try #require(await ledger.liveGrant(now: now))
        #expect(firstRestricted.ceiling == .restricted)
        #expect(secondRestricted.ceiling == .restricted)
        #expect(firstRestricted.grantID != secondRestricted.grantID)

        await ledger.grantSecret(now: now)
        let firstSecret = try #require(await ledger.liveGrant(now: now))
        await ledger.grantSecret(now: now)
        let secondSecret = try #require(await ledger.liveGrant(now: now))
        #expect(firstSecret.ceiling == .secret)
        #expect(secondSecret.ceiling == .secret)
        #expect(firstSecret.grantID != secondSecret.grantID)
        #expect(secondSecret.grantID != secondRestricted.grantID)
    }

    @Test func grantLedgerSecretGrantIDWinsWhenBothLive() async throws {
        let now = Date(timeIntervalSince1970: 1_783_179_600)
        let ledger = SensitivityGrantLedger()
        await ledger.grantRestricted(now: now, calendar: utcCalendar)
        let restricted = try #require(await ledger.liveGrant(now: now))
        await ledger.grantSecret(now: now)
        let secret = try #require(await ledger.liveGrant(now: now))
        #expect(secret.ceiling == .secret)
        #expect(secret.grantID != restricted.grantID)
        let afterSecretExpiry = try #require(await ledger.liveGrant(now: now.addingTimeInterval(1800)))
        #expect(afterSecretExpiry.ceiling == .restricted)
        #expect(afterSecretExpiry.grantID == restricted.grantID)
    }

    @Test func grantLedgerLockClearsTheGrantID() async throws {
        let now = Date(timeIntervalSince1970: 1_783_179_600)
        let ledger = SensitivityGrantLedger()
        #expect(await ledger.liveGrant(now: now)?.grantID == nil)
        await ledger.grantRestricted(now: now, calendar: utcCalendar)
        await ledger.grantSecret(now: now)
        await ledger.lock()
        #expect(await ledger.liveGrant(now: now)?.grantID == nil)
    }

    @Test func grantLedgerNeverReturnsAnExpiredGrantID() async throws {
        let now = Date(timeIntervalSince1970: 1_783_179_600)
        let ledger = SensitivityGrantLedger()
        await ledger.grantSecret(now: now)
        #expect(await ledger.liveGrant(now: now.addingTimeInterval(1800))?.grantID == nil)
        await ledger.grantRestricted(now: now, calendar: utcCalendar)
        #expect(await ledger.liveGrant(now: now.addingTimeInterval(86_400))?.grantID == nil)
    }
}
