// MountSkip.swift

import Foundation

/// One mount the admission skipped: it gets no host, and the serve goes on.
struct MountSkip: Equatable, Sendable {
    /// The skipped mount's estate.
    let estateUUID: UUID
    /// The skipped mount's provenance, nil when the caller gave none.
    let provenance: MountProvenance?
    /// Why it was skipped.
    let reason: MountSkipReason

    /// The one stderr line that reports the skip, in the format both ports
    /// share (S-216, S-223):
    /// `mootx01 serve: mount '<name>' skipped: <message><action>.`
    ///
    /// `<message>` is the Rust coordinator's text for an estate already served,
    /// the same for both reasons, with the UUID lowercase as Rust's `Uuid`
    /// displays it. `<name>` is the recorded name (also for a mount both recorded
    /// and given by `--mount`), the `--mount` argument with its connection
    /// password redacted, or the lowercase UUID when there is no provenance;
    /// `<action>` is the unmount command, the flag to remove, both joined by
    /// ` and ` (the flag's argument redacted), or nothing. Wherever a `--mount`
    /// argument appears it is rendered by `commandLineArgument`, as
    /// `#<position> <redacted argument>`. The banner is the
    /// literal `mootx01 serve` because the Swift resident has no banner of its
    /// own and the product's serve command is the only host that passes mounts.
    /// The format literal is `MountSkipLogLine.text`.
    var message: String { logLine.text }

    /// The skip line in parts: `<name>` as the mount, `<message>` as the
    /// reason, `<action>` as the action (see `message`).
    var logLine: MountSkipLogLine {
        let uuid = estateUUID.uuidString.lowercased()
        let served = "estate \(uuid) is already served; an estate is served once"
        switch provenance {
        case .recorded(let name):
            return MountSkipLogLine(privateMount: name, publicReason: served,
                                    privateAction: "; run `mootx01 db unmount \(name)`")
        case .commandLine(let argument, let position):
            let name = Self.commandLineArgument(argument, position: position)
            return MountSkipLogLine(privateMount: name, publicReason: served,
                                    privateAction: "; remove `--mount \(name)` from the command")
        case .recordedAndCommandLine(let name, let argument, let position):
            let flag = Self.commandLineArgument(argument, position: position)
            return MountSkipLogLine(privateMount: name, publicReason: served,
                                    privateAction: "; run `mootx01 db unmount \(name)` and remove `--mount \(flag)` from the command")
        case nil:
            return MountSkipLogLine(privateMount: uuid, publicReason: served, privateAction: "")
        }
    }

    /// The one rendering of a `--mount` argument on the skip line:
    /// `#<position> <argument with its connection password redacted>`. The
    /// position names which `--mount` it was, because two arguments can mask
    /// to the same text (`host=***`). Shared with the Rust twin's literal.
    private static func commandLineArgument(_ argument: String, position: Int) -> String {
        "#\(position) \(AriaResident.redactConnectionPassword(argument))"
    }
}
