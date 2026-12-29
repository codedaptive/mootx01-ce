import Foundation

/// Device-wide operator opt-in, independent of estate quality preferences.
/// The product passes its configuration directory; this store never chooses a
/// repository, model root or synced estate path.
public enum RuntimeMemoryPreference {
    public static let key = "runtime_memory_budget_bytes"
    public static let fileName = "runtime-memory-budget.json"
    /// Reads the budget stored as `fileName` in `directory`, or returns nil when that
    /// file is absent. Accepts UTF-8 containing one positive JSON integer literal in
    /// the `Int64` range, surrounded only by optional spaces, tabs, LF or CR.
    /// Signs, leading zeros, fractions, exponents, quotes and a BOM are refused.
    ///
    /// - Throws: Only `RuntimeFailure.resourceDenied`, for an invalid value or any
    ///   file read failure other than a missing file.
    public static func read(directory: URL) throws -> Int64? {
        do {
            // JSON whitespace is limited to space, tab, LF and CR.
            let whitespace: [UInt8] = [0x20, 0x09, 0x0A, 0x0D]
            let literal = try Data(contentsOf: directory.appendingPathComponent(fileName))
                .drop(while: { whitespace.contains($0) }).reversed()
                .drop(while: { whitespace.contains($0) }).reversed()
            // Scan before decoding: only ASCII digits qualify, and a BOM must not be consumed.
            guard let first = literal.first, (0x31...0x39).contains(first),
                  literal.allSatisfy({ (0x30...0x39).contains($0) }),
                  let bytes = Int64(String(decoding: literal, as: UTF8.self)) else {
                throw RuntimeFailure.resourceDenied
            }
            return bytes
        } catch let error as CocoaError where error.code == .fileReadNoSuchFile {
            return nil
        } catch {
            throw RuntimeFailure.resourceDenied
        }
    }
    /// Stores positive `bytes` as a JSON integer literal in `directory`, creating the
    /// directory when it is missing. The file is written atomically and its
    /// permissions are set to 0600.
    ///
    /// - Throws: Only `RuntimeFailure.resourceDenied`, for nonpositive `bytes` or any
    ///   filesystem failure. Nonpositive `bytes` create no file or directory.
    public static func write(bytes: Int64, directory: URL) throws {
        guard bytes > 0 else { throw RuntimeFailure.resourceDenied }
        do {
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            let url = directory.appendingPathComponent(fileName)
            try JSONEncoder().encode(bytes).write(to: url, options: .atomic)
            try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: url.path)
        } catch {
            throw RuntimeFailure.resourceDenied
        }
    }
    /// Applies the stored budget to `manager` through `setMemoryBudget(bytes:)`. When
    /// no budget file exists, the manager is left unchanged.
    ///
    /// - Throws: the errors of `read(directory:)`, and `RuntimeFailure.resourceDenied`
    ///   from `setMemoryBudget(bytes:)` when the stored budget is below the manager's
    ///   accounted usage.
    public static func apply(directory: URL, manager: ModelRuntimeManager) async throws {
        if let bytes = try read(directory: directory) { try await manager.setMemoryBudget(bytes: bytes) }
    }
}
