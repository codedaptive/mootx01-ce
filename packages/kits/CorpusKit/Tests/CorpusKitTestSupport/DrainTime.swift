// The drain-timestamp tests' instants and texts, shared by the unit suite
// (DrainTimestampParityTests) and the integration suite (DrainClockOnEncodedTests).
// Instants match rust/tests/drain_time/mod.rs; the texts are not shared (Rust's differ).
import Foundation

public enum DrainTime {
    public static let first = date(1_000_000)
    public static let remove = date(2_000_000)
    public static let batch = date(3_000_000)
    public static let textA = "harbour"
    public static let textB = "copper"
    public static let textC = "signal"

    public static func date(_ millis: Int64) -> Date {
        Date(timeIntervalSince1970: Double(millis) / 1000)
    }
}
