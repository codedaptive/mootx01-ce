// InstallCommand+StalePlaintextDeclaration.swift
//
// The estate-file readability probe and the stale --no-encrypt declaration clear that `run` calls.

import ArgumentParser
import AriaMCP
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity
import PersistenceKit

extension InstallCommand {
    /// Whether the estate file's header can be read, as far as a probe that never
    /// opens the file can tell. The posture decision stays with the classifier
    /// (`EstateOpenPosture.fileState`); this only chooses the wording of a
    /// ciphertext result, so a path that cannot be read is not reported as an
    /// encrypted estate.
    ///
    /// The probe does not open the file, so a FIFO at the path, or behind a link,
    /// cannot block it. `access` and `stat` both follow links: a dangling link
    /// fails, and so does a file without read permission or a parent directory
    /// without search permission. Only a readable regular file counts as readable,
    /// so a link to a directory, FIFO, socket or device does not.
    static func estateFileCanBeRead(_ url: URL) -> Bool {
        guard access(url.path, R_OK) == 0 else { return false }
        var entry = stat()
        guard stat(url.path, &entry) == 0 else { return false }
        return (entry.st_mode & S_IFMT) == S_IFREG
    }

    static func clearStalePlaintextDeclaration(
        estate: EstateRecord, now: Date,
        provideKey: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))?,
        clearDeclaration: (EstateRecord) throws -> Bool = UpgradeCommand.clearPlaintextDeclarationBeforeKey,
        refreshManifest: (EstateRecord, Date) throws -> Void = {
            _ = try EstateManifestRefresh.refreshCurrent(
                estate: $0, encryption: .encrypted, declaration: try EstateManifestRefresh.declaredEncryption($0),
                admission: nil, now: $1)
        }
    ) throws {
        try EstateCatalog.refuseInsideInstallTree(estate.directory)
        var keyWasProvided = false
        if estate.kind == .registered, let provideKey {
            do {
                _ = try clearDeclaration(estate)
            } catch let mismatch as EstateOpenPosture.PostureMismatch {
                throw mismatch
            } catch {
                throw StalePlaintextDeclarationError.manifestWriteFailedWithoutKey(String(describing: error))
            }
            do {
                _ = try provideKey(estate)
            } catch {
                throw StalePlaintextDeclarationError.provisionFailed(String(describing: error))
            }
            keyWasProvided = true
        }
        do {
            try refreshManifest(estate, now)
        } catch {
            if keyWasProvided {
                throw StalePlaintextDeclarationError.manifestWriteFailedKeyKept(String(describing: error))
            }
            throw StalePlaintextDeclarationError.manifestWriteFailedWithoutKey(String(describing: error))
        }
    }
}
