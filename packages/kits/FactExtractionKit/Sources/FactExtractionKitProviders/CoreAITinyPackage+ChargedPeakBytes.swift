#if os(macOS) && canImport(CoreAI)
import MootProductIdentity
import os

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "FactExtractionKitProviders")

extension CoreAITinyPackage {
    /// The label the Tiny's charge line names (`chargeLogging`).
    static let chargeLabel = "Tiny"

    /// The Tiny's admission charge (`chargeLogging` under `chargeLabel`): the
    /// measured peak when it is at least the installed bytes, otherwise the
    /// installed bytes with the one line `chargeLogging` writes, sent to OSLog
    /// as a notice. No measured peak charges the installed bytes.
    public static func chargedPeakBytes(measuredPeakBytes: Int64?, installed: Int64) -> Int64 {
        chargeLogging(measuredPeakBytes: measuredPeakBytes, installed: installed, label: chargeLabel) { line in
            log.notice("\(line, privacy: .public)")
        }
    }
}
#endif
