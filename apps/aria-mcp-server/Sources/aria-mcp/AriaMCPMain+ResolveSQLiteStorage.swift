import Foundation
import AriaMCP
import GeniusLocusKit
import PersistenceKit

extension AriaMCPMain {
    static func resolveSQLiteStorage(estate: EstateRecord, registered: Bool, frozen: Bool) async -> ResolvedStorage {
        Logging.stderr.log("ARIA_MCP starting (estate: \(estate.name) [\(estate.kind.rawValue)] at \(estate.directory.path), SQLite backend)")
        if frozen && !AriaMCPMain.holdsEstate(at: estate.databaseURL) {
            fputs("ARIA_MCP fatal: frozen mode requires an existing estate.\n", stderr)
            exit(1)
        }
        let resolved: (encryption: EstateEncryptionConfig, posture: EstateOpenPosture.Posture, keyOrigin: EstateOpenPosture.KeyOrigin?, declaration: EstateManifest.Encryption?)
        do {
            resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: estate)
        } catch {
            fputs("ARIA_MCP fatal: estate encryption posture unavailable: \(error)\n", stderr)
            exit(1)
        }
        if !registered {
            Logging.stderr.log("ARIA_MCP: transient estate — identity in memory, no federation, no Keychain writes")
        } else {
            AriaMCPMain.reportPlaintextCreation(resolved.posture, manifestPath: estate.manifestURL.path, warn: Logging.stderr.log)
        }
        AriaMCPMain.reportEncryptionPending(
            { try EstateOpenPosture.encryptionPending(for: estate) },
            warn: Logging.stderr.log)
        do {
            let opened = try EstateOpenPosture.requireRequestedPosture(
                declared: resolved.declaration ?? EstateOpenPosture.declaredEncryption(for: resolved.encryption),
                for: estate, custody: KeychainEstateKeyCustody())
            let checked = try await AriaMCPMain.checkedSQLiteStorage(
                databaseURL: estate.databaseURL, encryption: resolved.encryption, frozen: frozen)
            if let token = checked.newDatabase, !frozen {
                return ResolvedStorage(
                    storage: checked.storage, formatStep: .create(token),
                    newEstateEncryption: (opened, resolved.declaration),
                    redactedSecret: nil)
            }
            return ResolvedStorage(storage: checked.storage, formatStep: .none, newEstateEncryption: nil, redactedSecret: nil)
        } catch EstateFormatError.migrationRequired(_, let cause) {
            fputs("\(AriaMCPMain.MigrationRequiredRefusal(path: estate.databaseURL.path, cause: cause))\n", stderr)
            exit(1)
        } catch let mismatch as EstateOpenPosture.PostureMismatch {
            fputs("\(AriaMCPMain.PostureMismatchRefusal(path: estate.databaseURL.path, mismatch: mismatch))\n", stderr)
            exit(1)
        } catch let error as EstateFormatError {
            fputs("ARIA_MCP fatal: \(error)\n", stderr)
            exit(1)
        } catch let refusal as AriaMCPMain.PreLedgerRefusal {
            fputs("\(refusal)\n", stderr)
            exit(1)
        } catch {
            fputs("ARIA_MCP fatal: cannot open SQLite at '\(estate.databaseURL.path)': \(error)\n", stderr)
            exit(1)
        }
    }
}
