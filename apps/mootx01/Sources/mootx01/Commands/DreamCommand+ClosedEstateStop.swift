// DreamCommand+ClosedEstateStop.swift
//
// DreamCommand.stopIfEstateClosed: how a dream step ends the run when the
// estate closed under it.

#if os(macOS)
import ArgumentParser

extension DreamCommand {
    /// Ends the dream run when `error` is GLK's `estateNotOpen`: logs the closed-estate line
    /// (ClosedEstateLine) for `step` and throws `ExitCode.failure`, so no later step runs against
    /// an estate that is gone. For any other error it returns, and the caller handles the error.
    static func stopIfEstateClosed(_ error: any Error, step: String, log: (String) -> Void) throws {
        guard let line = ClosedEstateLine.line(command: "dream", step: step, error: error) else { return }
        log(line)
        throw ExitCode.failure
    }
}
#endif
