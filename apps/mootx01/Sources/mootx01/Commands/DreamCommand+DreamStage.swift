// DreamCommand+DreamStage.swift

#if os(macOS)
import ArgumentParser
import AriaMCP
import GeniusLocusKit

extension DreamCommand {
    /// Runs one stage of a dream pass. A `DreamDutyRefusal` or an `ExitCode` from inside passes up
    /// unchanged, so a stop inside the body ends the pass; the HLC's
    /// `counterExhausted` passes up as a `DreamDutyRefusal` when the stage is given `duty`;
    /// GLK's `estateNotOpen` logs the closed-estate line (ClosedEstateLine) and ends the run with
    /// `ExitCode.failure`; any other error logs a warning and the pass continues.
    static func runDreamStage(
        _ label: String,
        refusing duty: DutyKind? = nil,
        log: (String) -> Void = { Logging.stderr.log($0) },
        _ body: () async throws -> Void
    ) async throws {
        do {
            if let duty {
                try await DreamDutyRefusal.passUp(duty, body)
            } else {
                try await body()
            }
        } catch let refusal as DreamDutyRefusal {
            throw refusal
        } catch let exit as ExitCode {
            throw exit
        } catch {
            try stopIfEstateClosed(error, step: label, log: log)
            log("mootx01 dream warning: \(label) error: \(error) — continuing")
        }
    }
}
#endif
