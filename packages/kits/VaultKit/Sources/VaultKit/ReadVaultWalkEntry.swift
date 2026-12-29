import Foundation

/// The UTF-8 text of the vault walk's note `name` in the open folder `parent`,
/// or `nil` when the walk skips it.
///
/// The note is opened relative to `parent` with `openVaultComponent`, which
/// never follows a link: a note swapped for a link (live or dangling) after
/// the listing is skipped, and so is one that is no longer a regular file
/// (a FIFO included). The bytes come from the descriptor, not the path. `url`
/// is the note's path, used only in error texts.
///
/// Not `readContainedVaultFile`: its lexical gate refuses names the walk
/// imports (a leading `~`, a backslash), and it throws where the walk skips.
///
/// Errors: a missing file throws `CocoaError(.fileReadNoSuchFile)`, a file it
/// may not read `CocoaError(.fileReadNoPermission)`, and text that is not
/// UTF-8 `CocoaError(.fileReadInapplicableStringEncoding)`; any other open
/// failure (a socket swapped in included: nothing is read) or a failed
/// `fstat` throws its `POSIXError`, and a read failure is rethrown as it is.
func readVaultWalkEntry(_ name: String, in parent: VaultFolderHandle, path url: URL) throws -> String? {
    let component: VaultComponent
    do {
        component = try openVaultComponent(name, in: parent, as: .file)
    } catch let error as POSIXError where error.code == .ENOENT {
        throw CocoaError(.fileReadNoSuchFile, userInfo: [NSFilePathErrorKey: url.path])
    } catch let error as POSIXError where error.code == .EACCES {
        throw CocoaError(.fileReadNoPermission, userInfo: [NSFilePathErrorKey: url.path])
    }
    guard case .file(let handle) = component else { return nil }
    guard let text = String(data: try handle.readToEnd() ?? Data(), encoding: .utf8) else {
        throw CocoaError(.fileReadInapplicableStringEncoding, userInfo: [NSFilePathErrorKey: url.path])
    }
    return text
}
