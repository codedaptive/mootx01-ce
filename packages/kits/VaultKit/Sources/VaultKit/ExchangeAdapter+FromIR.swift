import Foundation

extension ExchangeAdapter {
    /// Write canonical notes out as the external tool's export document, the
    /// programmatic exit under data-movement privacy tiers.
    ///
    /// `VaultAdapter` conformance: as with `toIR`, the "vault" is a single
    /// JSON export file, so `vaultURL` is the destination file's URL.
    /// Intermediate directories are created as needed; the adapter writes
    /// only that one file. The protocol carries no corpus name, so the
    /// document's `name` is derived from the destination filename without
    /// its extension (e.g. `…/my-estate.json` → `"my-estate"`); callers
    /// that need an explicit name use `encode(_:)` with a `ExchangeExport`.
    ///
    /// Output is deterministic (see `encode(_:)`), and this is a pure
    /// transform of exactly the notes handed in: tier filtering and audit
    /// receipts happen upstream in `VaultBridge.export`. The adapter never
    /// re-implements tier logic.
    ///
    /// ## Symlink guard and staging
    ///
    /// The destination file is checked for a pre-existing symlink before the
    /// write, so a link planted at the output path (e.g. `estate.json → /etc/passwd`)
    /// is refused rather than followed. The check uses `resourceValues(forKeys:)`
    /// with `.isSymbolicLinkKey`, which does not follow the link itself.
    ///
    /// The bytes then go through `stageAndRename(_:to:)`: a fresh, randomly named
    /// stage file in the destination's directory, created exclusively without
    /// following a link at mode `0o600`, fsynced, checked again for a symlink at
    /// the destination, and hard-linked to it. An existing entry at the
    /// destination is never replaced: any entry there (symbolic link, file,
    /// directory) throws `VaultKitError.exportTargetExists`. On a filesystem
    /// without hard links the destination is created exclusively and written
    /// directly. The exported file is owner-only. A failed system call throws
    /// its `POSIXError`.
    public func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws {
        let name = vaultURL.deletingPathExtension().lastPathComponent
        let export = ExchangeExport(name: name, notes: notes)
        let data = try encode(export)
        try FileManager.default.createDirectory(
            at: vaultURL.deletingLastPathComponent(),
            withIntermediateDirectories: true
        )
        // Refuse a symlink at the destination with `exportTargetExists` before
        // anything is written. `.isSymbolicLinkKey` does not follow the link. Any
        // other existing entry is refused the same way by stageAndRename.
        if let values = try? vaultURL.resourceValues(forKeys: [.isSymbolicLinkKey]),
           values.isSymbolicLink == true {
            throw VaultKitError.exportTargetExists(vaultURL.path)
        }
        try Self.stageAndRename(data, to: vaultURL)
    }
}
