import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import MootEstateOpen
import PersistenceKitSchemaMigrations

extension UpgradeCommand {
    static func refreshManifest(
        estate: EstateRecord, admission: SchemaUpgradeAdmission, now: Date,
        provideKey: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))?,
        clearDeclaration: (EstateRecord) throws -> Bool = UpgradeCommand.clearPlaintextDeclarationBeforeKey,
        refresh: (EstateRecord, EstateManifest.Encryption, EstateManifest.Encryption?, SchemaUpgradeAdmission?, Date)
            throws -> GeniusLocusKitSchemaMigrations.ManifestRefreshOutcome = EstateManifestRefresh.refreshCurrent
    ) -> ManifestRefreshOutcome {
        let fileState = EstateOpenPosture.fileState(at: estate.databaseURL)
        if fileState == .absent || fileState == .empty {
            do {
                try EstateCatalog.refuseInsideInstallTree(estate.directory)
            } catch {
                return .insideInstallTree(error)
            }
        }
        let cleared: Bool
        do {
            cleared = try clearDeclaration(estate)
        } catch {
            return .declarationRemovalFailed(error)
        }
        if cleared {
            var status = stat()
            if lstat(estate.manifestURL.path, &status) == 0 {
                return .declarationRepairFailed("the plaintext declaration is still present after its removal")
            }
            let code = errno
            guard code == ENOENT else {
                return .declarationRepairFailed(
                    "the plaintext declaration's removal could not be confirmed: "
                        + "\(String(cString: strerror(code))) (os error \(code))")
            }
            if fileState == .plaintext { return .unchanged }
        }
        let declared: EstateManifest.Encryption?
        do {
            declared = try EstateManifestRefresh.declaredEncryption(estate)
        } catch {
            return .writeFailed(error)
        }
        let posture: EstateManifest.Encryption =
            estate.backend != .sqlite && fileState == .absent && declared != .off
            ? .plaintext
            : manifestPosture(for: fileState, declared: declared)
        if estate.backend == .sqlite, posture == .encrypted, estate.kind == .registered,
           fileState == .empty || fileState == .absent, let provideKey {
            do {
                _ = try provideKey(estate)
            } catch {
                return .keyProvisionFailed(error)
            }
        }
        do {
            schemaStepRecorder?(.manifestRefresh)
            switch try refresh(estate, posture, keptDeclaration(for: fileState, declared: declared), admission, now) {
            case .written: return .refreshed
            case .alreadyMatched: return .unchanged
            case .pending: return .pending
            }
        } catch {
            return .writeFailed(error)
        }
    }

    func refreshManifest(
        estate: EstateRecord,
        provideKey: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))?,
        admission: SchemaUpgradeAdmission, now: Date
    ) throws {
        switch Self.refreshManifest(estate: estate, admission: admission, now: now, provideKey: provideKey) {
        case .declarationRepairFailed(let reason):
            print("  ✗ stale plaintext declaration not repaired for estate '\(estate.name)' at \(estate.directory.path): \(reason)")
            throw StepRefusal.declarationRepairFailed(reason)
        case .declarationRemovalFailed(let error):
            #if canImport(Security)
            if let mismatch = error as? EstateOpenPosture.PostureMismatch {
                print(RequestedPosture.refusalLine(command: "upgrade", mismatch))
                throw mismatch
            }
            #endif
            print("  ✗ stale plaintext declaration not repaired for estate '\(estate.name)' at \(estate.directory.path): \(error)")
            throw error
        case .refreshed:
            print("  ✓ estate manifest refreshed (format \(EstateFormatVersion.current), schema \(GeniusLocusKitSchema.version))")
        case .unchanged, .pending:
            break
        case .insideInstallTree(let error):
            print("  ✗ estate manifest not refreshed: \(error)")
            throw error
        case .keyProvisionFailed(let error):
            print("  ✗ estate manifest not refreshed: no install key for \(estate.directory.path): \(error)")
        case .writeFailed(let error):
            if let mismatch = error as? EstateOpenPosture.PostureMismatch {
                throw Self.refusePosture(mismatch)
            }
            print("  ✗ estate manifest not refreshed: \(error)")
            throw error
        }
    }
}
