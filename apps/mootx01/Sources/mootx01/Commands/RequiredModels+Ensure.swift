// RequiredModels+Ensure.swift
//
// Ensuring a required package: verify, stage from a payload or a fetched asset, place.

import CryptoKit
import Foundation
import MootInstallerCore
import MootProductIdentity

extension RequiredModels {
    private struct ReleaseUnavailable: Error {
        let outcome: Outcome
    }

    /// Ensure every package, in list order.
    func ensureAll(_ packages: [Package]) async -> [Outcome] {
        var outcomes: [Outcome] = []
        for package in packages { outcomes.append(await ensure(package)) }
        return outcomes
    }

    /// Ensure one package (the steps in RequiredModels.swift's file comment).
    func ensure(_ package: Package) async -> Outcome {
        let fm = FileManager.default
        let target = modelsDirectory.appendingPathComponent(package.id, isDirectory: true)
        if Self.verify(package, at: target) == nil { return .unchanged(id: package.id) }
        do { try fm.createDirectory(at: modelsDirectory, withIntermediateDirectories: true) } catch {
            return .refused(id: package.id, reason: "the models directory could not be created: \(error.localizedDescription)")
        }
        let token = "\(getpid())-\(UInt64(Date().timeIntervalSince1970 * 1_000_000_000))"
        let staging = modelsDirectory.appendingPathComponent(".staging-\(package.id)-\(token)", isDirectory: true)
        let tarball = modelsDirectory.appendingPathComponent(".download-\(package.id)-\(token).tar.gz")
        let replaced = modelsDirectory.appendingPathComponent("\(ModelPackageInstaller.keptPrefix)\(package.id)-\(token)", isDirectory: true)
        let outcome: Outcome
        var keepReplaced = false
        do {
            let (root, source) = try await stage(package, staging: staging, tarball: tarball)
            try place(root, at: target, replaced: replaced)
            outcome = .installed(id: package.id, source: source)
        } catch let unavailable as ReleaseUnavailable {
            outcome = unavailable.outcome
        } catch let refusal as ModelPackageInstaller.Refusal {
            keepReplaced = refusal.keepReplaced
            outcome = .refused(id: package.id, reason: refusal.reason)
        } catch let error as ModelInstallError {
            outcome = .refused(id: package.id, reason: error.reason)
        } catch {
            outcome = .refused(id: package.id, reason: "\(error)")
        }
        var leftovers: [String] = []
        for path in [staging, tarball, replaced] where !(keepReplaced && path == replaced) {
            do { try ModelPackageInstaller.removeTree(path) } catch { leftovers.append("\(path.path) could not be removed: \(error)") }
        }
        guard !leftovers.isEmpty else { return outcome }
        switch outcome {
        case .refused(let id, let reason): return .refused(id: id, reason: "\(reason); \(leftovers.joined(separator: "; "))")
        default:
            let text = "mootx01: warning: \(leftovers.joined(separator: "; "))\n"
            Mootx01Output.standardError(text) { FileHandle.standardError.write(Data(text.utf8)); return true }
            return outcome
        }
    }

    /// Stage a verified copy of `package` under `staging`, from a payload when
    /// one verifies, else from its fetched release asset. Returns the staged
    /// package root and the source named in the outcome line.
    private func stage(_ package: Package, staging: URL, tarball: URL) async throws -> (URL, String) {
        let fm = FileManager.default
        let own = modelsDirectory.standardizedFileURL.path
        for payload in payloadDirectories where payload.standardizedFileURL.path != own {
            let source = payload.appendingPathComponent(package.id, isDirectory: true)
            guard Self.verify(package, at: source) == nil else { continue }
            try Self.copyTree(source, to: staging)
            if let reason = Self.verify(package, at: staging) {
                throw ModelInstallError("the release payload's copy did not verify once copied: \(reason)")
            }
            return (staging, "the release payload")
        }
        try await fetchAsset(package, to: tarball)
        let digest = try ReleaseDownloader.sha256Hex(fileURL: tarball)
        guard digest == package.sha256 else {
            throw ModelInstallError("the release asset's sha256 \(digest) differs from the list's \(package.sha256)")
        }
        do {
            try ReleaseDownloader.validateTarballMembers(tarballURL: tarball)
            try ReleaseDownloader.validateRegularMembers(tarballURL: tarball)
        } catch UpgradeError.extractionFailed(let reason) { throw ModelInstallError(reason) }
        try fm.createDirectory(at: staging, withIntermediateDirectories: false)
        let extracted = Result { try ModelPackageInstaller.extract(tarball, into: staging) }
        try ModelPackageInstaller.normalizeModes(staging)
        try extracted.get()
        // The asset holds the package under a directory named by its id, or
        // flat (as tools/encoder-models/fetch-release.sh accepts both).
        let nested = staging.appendingPathComponent(package.id, isDirectory: true)
        var isDirectory: ObjCBool = false
        let root = fm.fileExists(atPath: nested.path, isDirectory: &isDirectory) && isDirectory.boolValue ? nested : staging
        if let reason = Self.verify(package, at: root) {
            throw ModelInstallError("the release asset's package does not verify: \(reason)")
        }
        return (root, package.asset)
    }

    private func fetchAsset(_ package: Package, to tarball: URL) async throws {
        guard let url = Self.assetURL(package, repo: repo) else {
            throw ModelInstallError("no release asset URL could be formed for \(repo)")
        }
        do { try await fetch(url, tarball, Self.maximumArchiveBytes) }
        catch let error as ModelInstallError where error.httpStatus == 401 || error.httpStatus == 404 {
            switch try await fetchWithCredentials(package, to: tarball) {
            case .fetched: return
            case .noCredentials:
                throw ReleaseUnavailable(outcome: .releaseUnauthorized(
                    id: package.id, tag: package.releaseTag, asset: package.asset, repository: repo))
            case .missing:
                throw ReleaseUnavailable(outcome: .releaseMissing(
                    id: package.id, tag: package.releaseTag, asset: package.asset, repository: repo))
            case .credentialsRefused:
                throw ReleaseUnavailable(outcome: .releaseCredentialsRefused(
                    id: package.id, tag: package.releaseTag, asset: package.asset, repository: repo))
            }
        }
    }

    /// Rename `root` to `target`, moving an earlier copy aside first and back
    /// if the rename fails.
    private func place(_ root: URL, at target: URL, replaced: URL) throws {
        let fm = FileManager.default
        let hadEarlier = (try? fm.attributesOfItem(atPath: target.path)) != nil
        if hadEarlier {
            do { try fm.moveItem(at: target, to: replaced) } catch {
                throw ModelInstallError("the earlier copy could not be moved aside: \(error.localizedDescription)")
            }
        }
        do { try fm.moveItem(at: root, to: target) } catch {
            let reason = "the package could not be placed: \(error.localizedDescription)"
            guard hadEarlier else { throw ModelInstallError(reason) }
            do { try fm.moveItem(at: replaced, to: target) } catch {
                throw ModelPackageInstaller.Refusal(
                    reason: "\(reason); the earlier copy could not be restored and is kept at \(replaced.path): \(error.localizedDescription)",
                    keepReplaced: true)
            }
            throw ModelInstallError(reason)
        }
    }
}
