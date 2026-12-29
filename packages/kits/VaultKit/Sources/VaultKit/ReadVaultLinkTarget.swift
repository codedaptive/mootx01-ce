import Darwin
import Foundation

/// The target of the link `name` in `parent`, read from the link itself
/// (`readlinkat` relative to the parent's descriptor, never followed), with
/// its bytes kept as they are (a byte-order mark included), or `nil` when it
/// cannot be read, is empty, fills the buffer (it may be cut short) or is not
/// valid UTF-8.
func readVaultLinkTarget(_ name: String, in parent: VaultFolderHandle) -> String? {
    var buffer = [CChar](repeating: 0, count: Int(PATH_MAX))
    let count = readlinkat(parent.descriptor, name, &buffer, buffer.count)
    guard count > 0, count < buffer.count else { return nil }
    let bytes = buffer[..<count].map(UInt8.init(bitPattern:))
    // Invalid UTF-8 decodes to replacement characters, so its bytes differ.
    let text = String(decoding: bytes, as: UTF8.self)
    return Array(text.utf8) == bytes ? text : nil
}
