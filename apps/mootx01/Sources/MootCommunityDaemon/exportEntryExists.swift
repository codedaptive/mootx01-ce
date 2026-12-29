// exportEntryExists.swift
//
// The export paths' check that nothing already sits at the destination
// folder and name. Tests: CommunityTransferDestinationExistsTests
// (integration: the check needs a real filesystem).

import Foundation

/// True when any entry exists at `url.path`: a file, a directory, or a
/// symbolic link, a dangling one included.
///
/// Uses lstat(2), which does not follow a final symlink, so a link whose
/// target is missing still counts as an entry. Reads only; never touches
/// the entry.
func exportEntryExists(at url: URL) -> Bool {
    var status = stat()
    return lstat(url.path, &status) == 0
}
