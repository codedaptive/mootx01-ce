// EstateOpenPosture+resolveWithKeyOriginForFileCustody.swift
//
// The posture decision for an estate file through a supplied key custody.
// Part of EstateOpenPosture; the rule it serves is in EstateOpenPosture.swift.

import EstateEncryption
import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit

#if canImport(Security)
import Security
#endif
#if canImport(LocalAuthentication)
import LocalAuthentication
#endif
#if canImport(PersistenceKitSQLite)
import PersistenceKitSQLite
#endif

extension EstateOpenPosture {

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    static func resolveWithKeyOrigin(databaseURL: URL, registered: Bool, manifest: EstateManifest.Encryption?,
                                        custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws
        -> (encryption: EstateEncryptionConfig, posture: Posture, keyOrigin: KeyOrigin?, declaration: EstateManifest.Encryption?)
    {
        try resolveDeclared(databaseURL: databaseURL, registered: registered,
                            declaration: { try manifest ?? directoryManifestEncryption(databaseURL) },
                            keyOff: { manifest != nil && directoryDeclaresOff(databaseURL) }, custody: custody)
    }

    static func resolveDeclared(databaseURL: URL, registered: Bool,
                                declaration: () throws -> EstateManifest.Encryption?,
                                keyOff: () -> Bool,
                                custody: any GLKEstateKeyCustody) throws
        -> (encryption: EstateEncryptionConfig, posture: Posture, keyOrigin: KeyOrigin?, declaration: EstateManifest.Encryption?)
    {
        if isEmptyFileWithOtherLinks(databaseURL) {
            throw Error.estateFileHasOtherLinks(databaseURL: databaseURL)
        }
        try refusePreEncryptionOrphan(databaseURL)
        try refuseNewEstateInsideInstallTree(databaseURL)
        let manifest = try declaration()
        let file = try checkedFileState(at: databaseURL, declared: manifest)
        if manifest == .off { return (.off, .off, nil, manifest) }
        #if MOOTX01_HARNESS_KEYFILE
        if !keyOff(), let key = try harnessInstallKey(for: databaseURL) {
            switch file {
            case .plaintext: return (.plaintext, .existingPlaintext, nil, manifest)
            case .ciphertext: return (.fullDatabase(key: key), .existingEncrypted, .existing, manifest)
            case .absent, .empty:
                if manifest == .plaintext { return (.plaintext, .newPlaintextDeclared, nil, manifest) }
                return (.fullDatabase(key: key), .newEncrypted, .existing, manifest)
            }
        }
        #endif

        if !registered {
            switch file {
            case .absent, .empty: return (.plaintext, .newPlaintextDeclared, nil, manifest)
            case .plaintext: return (.plaintext, .existingPlaintext, nil, manifest)
            case .ciphertext:
                throw Error.encryptedEstateKeyMissing(
                    databaseURL: databaseURL,
                    underlying: "transient estates cannot hold a Keychain key; only a registered estate may be encrypted")
            }
        }

        switch file {
        case .absent, .empty:
            if manifest == .plaintext {
                return (.plaintext, .newPlaintextDeclared, nil, manifest)
            }
            if keyOff() { throw Error.estateEncryptionOff(databaseURL: databaseURL) }
            let provided = try provideDeclaredKeyWithOrigin(databaseURL: databaseURL, declaredBeforeCustody: { manifest },
                                                            declaredAtMint: { $0 }, custody: custody)
            return (.fullDatabase(key: provided.key), .newEncrypted, provided.origin, manifest)
        case .ciphertext:
            do {
                if keyOff() { throw Error.estateEncryptionOff(databaseURL: databaseURL) }
                let key = try custodyExistingKey(databaseURL: databaseURL, custody: custody)
                return (.fullDatabase(key: key), .existingEncrypted, .existing, manifest)
            } catch {
                throw Error.encryptedEstateKeyMissing(databaseURL: databaseURL, underlying: custodyDetail(error))
            }
        case .plaintext:
            return (.plaintext, .existingPlaintext, nil, manifest)
        }
    }
    #endif
}
