import Foundation

/// The exact text the resident service last read at each vault-relative path (an
/// import's survivor reread) or wrote there (an export's agreed note), and the
/// paths an export skipped because their file changed after that read. A skipped
/// path is decided by the next import that reads it, which settles it.
struct ResidentReadTexts: Sendable, Equatable {

    /// Vault-relative path to the text last read or written at it.
    private(set) var texts: [String: String] = [:]

    /// Paths an export skipped and no import has settled since.
    private(set) var skipped: Set<String> = []

    /// Keep each path's text as read, replacing any earlier text at it.
    mutating func recordReads(_ texts: [String: String]) {
        self.texts.merge(texts) { _, read in read }
    }

    /// Keep `text` as the text an export wrote at `path`.
    mutating func wrote(path: String, text: String) {
        texts[path] = text
    }

    /// Mark `paths` as skipped by an export.
    mutating func skip(_ paths: Set<String>) {
        skipped.formUnion(paths)
    }

    /// Unmark `paths`: an import read them since the export skipped them.
    mutating func settle(_ paths: Set<String>) {
        skipped.subtract(paths)
    }

    /// True when an export skipped `path` and no import has settled it.
    func isSkipped(_ path: String) -> Bool {
        skipped.contains(path)
    }

    /// Drop `path`'s text and skip, as for a deleted note.
    mutating func forget(_ path: String) {
        texts[path] = nil
        skipped.remove(path)
    }

    /// Drop every text and skip.
    mutating func clear() {
        texts.removeAll()
        skipped.removeAll()
    }

    /// The `paths` whose file reads and differs from the text kept for them, or has
    /// no kept text. A missing or unreadable file is unchanged: the export writes it
    /// again, because vault deletions are reported, never applied.
    func changedSinceRead(_ paths: Set<String>, in files: any ResidentVaultFiles) -> Set<String> {
        paths.filter { path in (try? files.text(at: path)).map { $0 != texts[path] } ?? false }
    }
}
