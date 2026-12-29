import Foundation

/// Writes `text` to standard output. A failed write leaves nothing else to report on the stream, so
/// the exit status stays what the operation returned.
func writeStdout(_ text: String) {
    try? FileHandle.standardOutput.write(contentsOf: Data(text.utf8))
}
