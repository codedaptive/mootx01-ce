// Pins the manager's use of PersistenceKit's codec for the specified ObserverSink store-text rule.
import Foundation
import Testing
import PersistenceKit
@testable import MootManager

@Suite struct ObserverTimestampTextTests {
    @Test func observerTextEncodesNegativeHalfMillisecondHalfUp() {
        #expect(MootManager.iso8601String(from: Date(timeIntervalSince1970: -1.0625))
            == "1969-12-31T23:59:58.938Z")
    }

    @Test func observerTextEncodesPreGregorianInstantProleptic() {
        #expect(MootManager.iso8601String(from: Date(timeIntervalSince1970: -15_000_000_000.123))
            == "1494-09-01T21:19:59.877Z")
    }

    @Test func observerTextClampsToYearRange() {
        #expect(MootManager.iso8601String(from: Date(timeIntervalSince1970: 253_402_300_800.0))
            == "9999-12-31T23:59:59.999Z")
    }

    @Test func observerTextParsesPreGregorianAggregateTimestamp() {
        let text = "1494-09-01T21:19:59.877Z"
        let expected = ISO8601.date(epochMilliseconds: -15_000_000_000_123)
        let managerDate = MootManager.iso8601Date(from: text)
        let httpDate = HTTPReadAPI.parseISO(text)
        #expect(managerDate == expected, "manager epoch seconds: \(String(describing: managerDate?.timeIntervalSince1970))")
        #expect(httpDate == expected, "HTTP epoch seconds: \(String(describing: httpDate?.timeIntervalSince1970))")
    }

    @Test func observerTextGoldenVectors() {
        let vectors: [(TimeInterval, String)] = [
            (1_700_000_000.123, "2023-11-14T22:13:20.123Z"),
            (1_700_000_000.9996, "2023-11-14T22:13:21.000Z"),
            (-0.0004, "1970-01-01T00:00:00.000Z"),
            (0.0625, "1970-01-01T00:00:00.063Z"),
            (253_402_300_799.9996, "9999-12-31T23:59:59.999Z"),
            (-15_000_000_000.123, "1494-09-01T21:19:59.877Z"),
        ]
        for (seconds, expected) in vectors {
            #expect(MootManager.iso8601String(from: Date(timeIntervalSince1970: seconds)) == expected, "epoch seconds: \(seconds)")
        }
    }
}
