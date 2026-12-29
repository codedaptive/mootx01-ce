import Foundation
import MootProductIdentity
@testable import VaultKit

public final class MemoryResidentVaultFiles: ResidentVaultFiles, @unchecked Sendable {
    private struct File {
        var text: String
        var date: Date
    }

    public let vaultURL: URL
    private let rootExists: Bool
    private let lock = NSLock()
    private var files: [URL: File] = [:]
    private var unreadable: Set<URL> = []
    private var counter: TimeInterval = 0

    public init(root: URL = URL(fileURLWithPath: "/memory-vault-\(UUID().uuidString)", isDirectory: true),
         rootExists: Bool = true) {
        self.vaultURL = root.standardizedFileURL
        self.rootExists = rootExists
    }

    public func write(_ text: String, to url: URL) {
        lock.withLock {
            counter += 1
            files[url.standardizedFileURL] = File(text: text, date: Date(timeIntervalSince1970: 1_000_000 + counter))
        }
    }

    public func read(_ url: URL) throws -> String {
        try lock.withLock {
            let key = url.standardizedFileURL
            guard let file = files[key] else { throw CocoaError(.fileReadNoSuchFile) }
            guard !unreadable.contains(key) else { throw CocoaError(.fileReadNoPermission) }
            return file.text
        }
    }

    public func exists(_ url: URL) -> Bool {
        lock.withLock { files[url.standardizedFileURL] != nil }
    }

    public func remove(_ url: URL) throws {
        try lock.withLock {
            let key = url.standardizedFileURL
            guard files.removeValue(forKey: key) != nil else { throw CocoaError(.fileNoSuchFile) }
            unreadable.remove(key)
        }
    }

    public func move(_ from: URL, to: URL) throws {
        try lock.withLock {
            let source = from.standardizedFileURL
            let target = to.standardizedFileURL
            guard let file = files[source] else { throw CocoaError(.fileReadNoSuchFile) }
            guard files[target] == nil else { throw CocoaError(.fileWriteFileExists) }
            files[target] = file
            files.removeValue(forKey: source)
            if unreadable.remove(source) != nil { unreadable.insert(target) }
        }
    }

    public func copy(_ from: URL, to: URL) throws {
        try lock.withLock {
            let source = from.standardizedFileURL
            let target = to.standardizedFileURL
            guard let file = files[source] else { throw CocoaError(.fileReadNoSuchFile) }
            guard files[target] == nil else { throw CocoaError(.fileWriteFileExists) }
            files[target] = file
            if unreadable.contains(source) { unreadable.insert(target) }
        }
    }

    public func setModificationDate(_ date: Date, for url: URL) {
        lock.withLock { files[url.standardizedFileURL]?.date = date }
    }

    public func setUnreadable(_ value: Bool, _ url: URL) {
        lock.withLock {
            let key = url.standardizedFileURL
            if value { unreadable.insert(key) } else { unreadable.remove(key) }
        }
    }

    public func relativePath(_ url: URL) -> String {
        let root = vaultURL.path.unicodeScalars.last == "/" ? vaultURL.path : vaultURL.path + "/"
        let path = url.standardizedFileURL.path
        guard MootProductIdentity.hasUnicodeScalarPrefix(path, root) else { return path }
        return String(String.UnicodeScalarView(path.unicodeScalars.dropFirst(root.unicodeScalars.count)))
    }

    public func isDirectory() -> Bool { rootExists }

    public func markdownModificationDates() -> [String: Date] {
        lock.withLock {
            var result: [String: Date] = [:]
            for (url, file) in files {
                let path = relativePath(url)
                if isVisibleMarkdown(path) { result[path] = file.date }
            }
            return result
        }
    }

    private func isVisibleMarkdown(_ path: String) -> Bool {
        path.unicodeScalars.first != "/" && ObsidianAdapter.hasMarkdownSuffix(path) &&
            !vaultPathFields(path).contains { $0.unicodeScalars.first == "." }
    }

    public func notes(includingPaths: Set<String>?) throws -> [NoteIR] {
        let paths = lock.withLock { files.keys.map { relativePath($0) }.sorted() }
        var notes: [NoteIR] = []
        for path in paths {
            guard isVisibleMarkdown(path) else { continue }
            let name = (path as NSString).lastPathComponent
            guard name != "index.md", name != "log.md" else { continue }
            if let includingPaths, !includingPaths.contains(path) { continue }
            let raw = try text(at: path)
            let (frontmatter, body) = ObsidianAdapter.splitFrontmatter(raw)
            notes.append(NoteIR(
                stableSourceKey: ObsidianAdapter.dropMarkdownExtension(path),
                body: [Block(kind: "markdown", text: body)], frontmatter: frontmatter,
                links: ObsidianAdapter.parseAllLinks(in: body), tags: ObsidianAdapter.parseTags(in: body),
                originalPath: (path as NSString).deletingLastPathComponent,
                originDate: (frontmatter["created"] ?? frontmatter["date"]).map { OccurredAt(iso8601: $0) },
                source: nil, mootID: frontmatter["moot_id"].flatMap { UUID(uuidString: $0) }
            ))
        }
        return notes.sorted { $0.stableSourceKey < $1.stableSourceKey }
    }

    public func text(at relativePath: String) throws -> String {
        try read(ObsidianAdapter.containedVaultURL(forRelativePath: relativePath, under: vaultURL))
    }

    /// The in-memory file at `vaultURL/.moot/export-manifest.json`, which `read`
    /// and `write(_:to:)` of that URL also see.
    private var manifestURL: URL {
        vaultURL.appendingPathComponent(VaultExportManifest.relativePath).standardizedFileURL
    }

    public func readManifest() throws -> VaultExportManifest? {
        guard exists(manifestURL) else { return nil }
        return try VaultExportManifest.decode(Data(read(manifestURL).utf8))
    }

    /// Decode, merge and encode under the lock, as the disk merge does; touches
    /// `files` directly because `lock` is not reentrant.
    public func mergeManifest(_ stamps: [String: VaultExportManifestEntry], stampedAt: Date) throws {
        let key = manifestURL
        try lock.withLock {
            let base = try VaultExportManifest.mergeBase(files[key].map { Data($0.text.utf8) })
            let text = String(decoding: base.merging(stamps, stampedAt: stampedAt).encoded(), as: UTF8.self)
            counter += 1
            files[key] = File(text: text, date: Date(timeIntervalSince1970: 1_000_000 + counter))
        }
    }

    public func write(_ notes: [NoteIR], progress: VaultProgress?, withholding: Set<String>) throws {
        let keyByName = ObsidianAdapter.keyByName(for: notes)
        var folders: [String: [NoteIR]] = [:]
        for (offset, note) in notes.enumerated() {
            let path = note.stableSourceKey + ".md"
            let url = try ObsidianAdapter.containedVaultURL(forRelativePath: path, under: vaultURL)
            if !withholding.contains(path) {
                write(ObsidianAdapter.render(note, pureObsidianLinks: false, keyByName: keyByName), to: url)
            }
            let folder = (note.stableSourceKey as NSString).deletingLastPathComponent
            folders[folder, default: []].append(note)
            let processed = offset + 1
            if processed % 100 == 0 || processed == notes.count { progress?(processed, notes.count) }
        }
        for folder in folders.keys.sorted() {
            let children = folders[folder, default: []].sorted { $0.stableSourceKey < $1.stableSourceKey }
            var content = "# Index\n\n"
            for child in children {
                let name = (child.stableSourceKey as NSString).lastPathComponent
                content += "- [\(name)](\(name).md)\n"
            }
            let path = folder.isEmpty ? "index.md" : "\(folder)/index.md"
            let url = try ObsidianAdapter.containedVaultURL(forRelativePath: path, under: vaultURL)
            guard !withholding.contains(path) else { continue }
            write(content, to: url)
        }
    }
}
