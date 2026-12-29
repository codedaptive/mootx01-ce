// ModelPackageInstaller+Place.swift
//
// Placing one package: fetch, check, extract, validate, rename into place, write its keys.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

extension ModelPackageInstaller {
    func place(_ entry: ModelsManifest.Entry, selectorDirectory explicitSelector: URL?) async throws -> ModelInstallOutcome {
        let fm = FileManager.default
        try fm.createDirectory(at: modelsDirectory, withIntermediateDirectories: true)
        let target = modelsDirectory.appendingPathComponent(entry.id, isDirectory: true)
        let selector = entry.kind == .judge ? (explicitSelector ?? configuredSelector()) : nil
        if let existing = try? InstalledModelPackage.read(directory: target),
           existing.archiveSHA256 == entry.sha256, existing.weightsID == entry.weightsID,
           existing.files == entry.files.sorted(by: { $0.path < $1.path }),
           (try? existing.verify(directory: target)) != nil {
            if entry.kind == .judge { try Self.requireInstalledSelector(selector) }
            try writeKeys(try keys(entry.kind.rawValue, target))
            try clearCompiledEntries(entry, at: target)
            return .unchanged(id: entry.id)
        }
        let token = UUID().uuidString
        let tarball = modelsDirectory.appendingPathComponent(".download-\(entry.id)-\(token).tar.gz")
        let staging = modelsDirectory.appendingPathComponent(".staging-\(entry.id)-\(token)", isDirectory: true)
        let replaced = modelsDirectory.appendingPathComponent("\(Self.keptPrefix)\(entry.id)-\(token)", isDirectory: true)
        let result: Result<ModelInstallOutcome, Error>
        do {
            result = .success(try await stageAndPlace(entry, selector: selector, tarball: tarball, staging: staging,
                                                      replaced: replaced, target: target))
        } catch { result = .failure(error) }
        // Every temporary is removed whatever the result, and a removal that
        // fails is reported, never discarded; an earlier package that could not
        // be put back stays where the reason names it.
        var keepReplaced = false
        if case .failure(let error as Refusal) = result { keepReplaced = error.keepReplaced }
        var leftovers: [String] = []
        for url in [tarball, staging, replaced] where !(keepReplaced && url == replaced) {
            do { try Self.removeTree(url) } catch { leftovers.append("\(url.path) could not be removed: \(error.localizedDescription)") }
        }
        switch result {
        case .success(let outcome):
            if !leftovers.isEmpty {
                let text = "mootx01 models install: warning: \(leftovers.joined(separator: "; "))\n"
                Mootx01Output.standardError(text) { try? FileHandle.standardError.write(contentsOf: Data(text.utf8)); return true }
            }
            try clearCompiledEntries(entry, at: target)
            return outcome
        case .failure(let error):
            let reason = (error as? Refusal)?.reason ?? (error as? ModelInstallError)?.reason ?? "\(error)"
            throw ModelInstallError(leftovers.isEmpty ? reason : reason + "; " + leftovers.joined(separator: "; "))
        }
    }

    private static func requireInstalledSelector(_ selector: URL?) throws {
        var isDirectory: ObjCBool = false
        guard let selector, FileManager.default.fileExists(atPath: selector.path, isDirectory: &isDirectory),
              isDirectory.boolValue else {
            throw ModelInstallError("a judge package needs the finder package installed first")
        }
    }

    /// Clear the compiled-model cache entries of a finder or judge package at
    /// `target` (an extractor's, a base's and an adapter's are left alone). A Core AI entry the Neural
    /// Engine refuses aborts every load of its asset until it is removed, so an
    /// entry that cannot be removed refuses the install, naming the error.
    private func clearCompiledEntries(_ entry: ModelsManifest.Entry, at target: URL) throws {
        guard entry.kind == .finder || entry.kind == .judge else { return }
        do { try clearCompiledCache(target) } catch {
            throw ModelInstallError("the package is in place, but a compiled Core AI cache entry of its assets could not be removed: \(error.localizedDescription)")
        }
    }

    private func stageAndPlace(_ entry: ModelsManifest.Entry, selector: URL?, tarball: URL, staging: URL,
                               replaced: URL, target: URL) async throws -> ModelInstallOutcome {
        let fm = FileManager.default
        try await fetch(entry.url, tarball, entry.maximumArchiveBytes)
        let digest = try ReleaseDownloader.sha256Hex(fileURL: tarball)
        guard digest == entry.sha256 else {
            throw ModelInstallError("the tarball's sha256 \(digest) differs from the manifest's \(entry.sha256)")
        }
        do {
            try ReleaseDownloader.validateTarballMembers(tarballURL: tarball)
            try ReleaseDownloader.validateRegularMembers(tarballURL: tarball)
        } catch UpgradeError.extractionFailed(let reason) { throw ModelInstallError(reason) }
        try fm.createDirectory(at: staging, withIntermediateDirectories: false)
        let extracted = Result { try Self.extract(tarball, into: staging) }
        try Self.normalizeModes(staging)
        try extracted.get()
        let record: InstalledModelPackage
        do {
            record = try InstalledModelPackage(id: entry.id, kind: entry.kind.rawValue, runtime: entry.runtime,
                archiveSHA256: entry.sha256, weightsID: entry.weightsID, files: entry.files)
            if (try? fm.attributesOfItem(atPath: staging.appendingPathComponent(InstalledModelPackage.fileName).path)) != nil {
                throw ModelInstallError("the tarball holds \(InstalledModelPackage.fileName), which only the installer writes")
            }
            try record.encoded().write(to: staging.appendingPathComponent(InstalledModelPackage.fileName))
            try record.verify(directory: staging)
        } catch let error as InstalledModelPackageError { throw ModelInstallError(error.reason) }
        let validatedWeights: String?
        do { validatedWeights = try validate(entry.kind.rawValue, staging, selector) }
        catch { throw ModelInstallError("the package does not validate: \((error as? ModelInstallError)?.reason ?? "\(error)")") }
        if entry.kind == .extractor, let stated = validatedWeights, stated != entry.weightsID {
            throw ModelInstallError("the export receipt's weights_id \(stated) differs from the manifest's \(entry.weightsID)")
        }
        if entry.kind == .base || entry.kind == .adapter, let stated = validatedWeights, stated != entry.weightsDigest {
            throw ModelInstallError("the package's weights digest \(stated) differs from the manifest's weights_id \(entry.weightsID)")
        }
        let placedKeys = try keys(entry.kind.rawValue, staging).mapValues { value in
            value == staging.path || value.hasPrefix(staging.path + "/") ? target.path + value.dropFirst(staging.path.count) : value
        }
        let hadEarlier = (try? fm.attributesOfItem(atPath: target.path)) != nil
        if hadEarlier {
            do { try move(target, replaced) } catch {
                throw ModelInstallError("the earlier package could not be moved aside: \(error.localizedDescription)")
            }
        }
        func restore(_ reason: String) -> Refusal {
            guard hadEarlier else { return Refusal(reason: reason, keepReplaced: false) }
            do { try move(replaced, target) } catch {
                return Refusal(reason: "\(reason); the earlier package could not be restored and is kept at \(replaced.path): \(error.localizedDescription)",
                               keepReplaced: true)
            }
            return Refusal(reason: reason, keepReplaced: false)
        }
        do { try move(staging, target) } catch {
            throw restore("the package could not be placed: \(error.localizedDescription)")
        }
        do { try writeKeys(placedKeys) } catch {
            let reason = (error as? ModelInstallError)?.reason ?? "\(error)"
            do { try move(target, staging) } catch {
                throw Refusal(reason: "\(reason); the new package could not be withdrawn from \(target.path): \(error.localizedDescription)"
                    + (hadEarlier ? "; the earlier package is kept at \(replaced.path)" : ""), keepReplaced: hadEarlier)
            }
            throw restore(reason)
        }
        return .installed(id: entry.id, directory: target, weightsID: record.weightsID)
    }
}
