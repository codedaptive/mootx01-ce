// SignalLogBuilder.swift
//
// Reads the recall signal log keys through MootProductIdentity.Settings.load
// so `serve` can configure the estate's log (GeniusLocusKit `configureSignalLog`).
// Settings.load reads `signal_log` and `signal_log_run` from `config.json` under
// B-8a (R-65): a file that fails the rule, such as one with a leading BOM,
// configures no log. DEVELOPER MODE only: compiled under `MOOTX01_DEVELOPER`
// (the package trait `Developer`).

#if MOOTX01_DEVELOPER
import Foundation
import MootProductIdentity

public enum SignalLogBuilder {
    /// The log path (`signal_log`) and optional run id (`signal_log_run`), read
    /// through MootProductIdentity.Settings.load under B-8a (R-65). Returns nil
    /// when the path is absent, empty or non-string, or `config.json` fails B-8a
    /// (for example, a leading BOM); an absent, empty or non-string run id is nil.
    public static func target(settingsDirectory: URL) -> (path: String, runID: String?)? {
        let settings = MootProductIdentity.Settings.load(configurationDirectory: settingsDirectory)
        guard let path = settings.signalLog else { return nil }
        return (path, settings.signalLogRun)
    }
}
#endif
