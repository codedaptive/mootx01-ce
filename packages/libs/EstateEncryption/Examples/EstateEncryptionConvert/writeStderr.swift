import Foundation

/// Writes `text` to standard error. A failed write leaves nothing else to report on the stream, so
/// the exit status stays what the operation returned.
func writeStderr(_ text: String) {
    try? FileHandle.standardError.write(contentsOf: Data(text.utf8))
}
