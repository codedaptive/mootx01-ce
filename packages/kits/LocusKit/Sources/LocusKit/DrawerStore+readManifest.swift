// DrawerStore+readManifest.swift
//
// `readManifest`: Read all manifest keys into a typed snapshot.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Read all manifest keys into a typed snapshot. Absent required
    /// keys fall back to their v1 defaults; absent optional keys are
    /// nil. Per spec sections 5.9 and 7.8.1.
    public func readManifest() async throws -> ManifestValues {
        func req(_ key: ManifestKey, _ fallback: String = "") async throws -> String {
            try await getMeta(key: key.rawValue) ?? fallback
        }
        func reqInt(_ key: ManifestKey, _ fallback: Int = 0) async throws -> Int {
            Int(try await getMeta(key: key.rawValue) ?? "") ?? fallback
        }
        func reqInt64(_ key: ManifestKey, _ fallback: Int64 = 0) async throws -> Int64 {
            Int64(try await getMeta(key: key.rawValue) ?? "") ?? fallback
        }
        func reqDate(_ key: ManifestKey) async throws -> Date {
            let raw = try await getMeta(key: key.rawValue) ?? ""
            // Empty string means the manifest key is absent — return epoch-0
            // (the legitimate absent-value sentinel for manifest dates).
            // A non-empty string that fails to parse is unambiguous corruption:
            // throw instead of fabricating an epoch-0 date that would
            // misrepresent createdAt / lastModified timestamps.
            if raw.isEmpty { return Date(timeIntervalSince1970: 0) }
            guard let parsed = ISO8601.date(from: raw) else {
                throw LocusKitError.corruptStoredValue(
                    table: "manifest",
                    column: key.rawValue,
                    storedText: raw
                )
            }
            return parsed
        }
        func opt(_ key: ManifestKey) async throws -> String? {
            try await getMeta(key: key.rawValue)
        }
        func optInt(_ key: ManifestKey) async throws -> Int? {
            guard let raw = try await getMeta(key: key.rawValue) else { return nil }
            return Int(raw)
        }
        // Manifest stores binary identity material (the Ed25519 keypair)
        // as base64 TEXT, since the manifest table holds string values.
        // A present-but-undecodable value returns nil rather than
        // throwing, matching the tolerant fallback the other readers use.
        func optData(_ key: ManifestKey) async throws -> Data? {
            guard let raw = try await getMeta(key: key.rawValue) else { return nil }
            return Data(base64Encoded: raw)
        }

        return ManifestValues(
            manifestVersion:             try await req(.manifestVersion, "1.0"),
            schemaVersion:               try await req(.schemaVersion, "1.0"),
            estateUUID:                  try await req(.estateUUID),
            estateName:                  try await req(.estateName),
            ownerIdentifier:             try await req(.ownerIdentifier),
            latticeCitation:             try await req(.latticeCitation, "UDC:2024+Wikidata:2024-Q3"),
            frameworkProfile:            try await req(.frameworkProfile, "unspecified_v0"),
            frameworkProfileDefinition:  try await req(.frameworkProfileDefinition, "{}"),
            zoomWindowLow:               try await reqInt(.zoomWindowLow, 0),
            zoomWindowHigh:              try await reqInt(.zoomWindowHigh, 99),
            accessPosture:               try await reqInt64(.accessPosture),
            provenanceDefaults:          try await reqInt64(.provenanceDefaults),
            activeStorageMode:           try await reqInt64(.activeStorageMode, 8),
            tablesPresent:               try await req(.tablesPresent),
            createdAt:                   try await reqDate(.createdAt),
            lastModified:                try await reqDate(.lastModified),
            bitmapLayoutVersion:         try await req(.bitmapLayoutVersion, "v1.0"),
            provenanceBitmapVersion:     try await req(.provenanceBitmapVersion, "v1.0"),
            federationGroupID:           try await opt(.federationGroupID),
            miningPatternsHash:          try await opt(.miningPatternsHash),
            tinyModelID:                 try await opt(.tinyModelID),
            tinyModelTrainingCorpusSize: try await optInt(.tinyModelTrainingCorpusSize),
            operationalBitmapLayouts:    try await opt(.operationalBitmapLayouts),
            ed25519PublicKey:            try await optData(.ed25519PublicKey),
            ed25519PrivateKeyWrapped:    try await optData(.ed25519PrivateKeyWrapped)
        )
    }
}
