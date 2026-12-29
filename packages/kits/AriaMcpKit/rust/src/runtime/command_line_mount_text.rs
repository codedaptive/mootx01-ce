use super::redact_connection_password;

/// How a skip line shows a `--mount` argument: `#{position} {masked}`, the
/// argument's 1-based position among the command line's `--mount` arguments, then
/// the argument through `redact_connection_password`. Masking keeps only the text
/// up to the first `=` or `://`, so two arguments can read alike; the position
/// tells the operator which one to remove. Every place a skip line shows a
/// command-line argument goes through here. Twin of Swift
/// `MountSkip.commandLineArgument` (`Sources/AriaResident/MountSkip.swift`).
pub(super) fn command_line_mount_text(argument: &str, position: usize) -> String {
    format!("#{position} {}", redact_connection_password(argument))
}
