import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

extension UninstallCommand {
    static func stopIfEstateInsideTree() throws {
        guard let refusal = insideTreeRefusal(
            catalogURL: EstateCatalog.catalogURL,
            configurationDirectory: EstateCatalog.configurationDirectory,
            load: EstateCatalog.load
        ) else { return }
        FileHandle.standardError.write(Data((refusal + "\n").utf8))
        throw ExitCode.failure
    }

    static func insideTreeRefusal(
        catalogURL: URL, configurationDirectory: URL, load: () throws -> EstateCatalog
    ) -> String? {
        var info = stat()
        if lstat(catalogURL.path, &info) != 0, errno == ENOENT { return nil }
        let catalog: EstateCatalog
        do {
            catalog = try load()
        } catch EstateCatalogError.emptyCatalog {
            return nil
        } catch let EstateCatalogError.unreadableCatalog(_, detail) {
            return "refused: cannot read the estate catalog \(catalogURL.path): \(detail). Nothing was removed."
        } catch {
            return "refused: cannot read the estate catalog \(catalogURL.path): \(error). Nothing was removed."
        }
        var tree: URL?
        var lines: [String] = []
        for record in catalog.records {
            let files = DataRetention.externalEstateFiles(
                configurationDirectory: configurationDirectory,
                registeredEstateFiles: registeredEstateFiles(of: record))
            for file in files {
                do throws(EstateCatalogError) {
                    try EstateCatalog.refuseInsideInstallTree(file)
                } catch {
                    guard case let .insideInstallTree(_, hit) = error else { continue }
                    tree = tree ?? hit
                    lines.append("  \(record.name): \(file.path)")
                }
            }
        }
        guard let tree else { return nil }
        return ([
            "refused: uninstall removes \(tree.path), and these registered estates have files inside it:",
        ] + lines + [
            "Move each estate's folder outside \(tree.path) and register it at its new path, or delete it with `mootx01 db delete <name>`; then run uninstall again. Nothing was removed.",
        ]).joined(separator: "\n")
    }
}
