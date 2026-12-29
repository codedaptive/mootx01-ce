// CKRecordMapping+SecretSync.swift
//
// SecretSync immutable, content-addressed record mapping: build, decode,
// idempotency check and write admission.

import Foundation
import CloudKit
import ConvergenceKit

// MARK: - SecretSync v1 transport mapping

public extension CKRecordMapping {
    private static var secretSyncCanonicalBytesKey: String { "ss_canonical_bytes" }
    private static var secretSyncRecordDigestKey: String { "ss_record_digest" }

    /// Map a validated immutable value to its content-addressed CloudKit record.
    static func secretSyncRecord(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> CKRecord {
        let zoneID = SecretSyncCloudKitZones.zoneID(for: value.type)
        let recordID = CKRecord.ID(
            recordName: value.digest.bytes.secretSyncLowercaseHex,
            zoneID: zoneID
        )
        let record = CKRecord(recordType: value.type.rawValue, recordID: recordID)
        // These are opaque canonical/ciphertext bytes, never decomposed into
        // searchable CloudKit fields. The digest is repeated only to make a
        // closed identity check possible before canonical validation.
        record[secretSyncCanonicalBytesKey] = value.canonicalBytes as NSData
        record[secretSyncRecordDigestKey] = value.digest.bytes as NSData
        return record
    }

    /// Decode and fully validate one immutable SecretSync CloudKit record.
    static func decodeSecretSyncImmutableRecord(
        _ record: CKRecord,
        digester: any SecretSyncDigesting
    ) throws -> SecretSyncCloudKitImmutableRecord {
        guard let type = SecretSyncCloudKitRecordType(rawValue: record.recordType),
              type.isImmutable else {
            throw SecretSyncCloudKitError.unsupportedRecordType
        }
        try validateSecretSyncImmutableTransportShape(record, type: type)
        guard let canonicalBytes = record[secretSyncCanonicalBytesKey] as? Data,
              let digestBytes = record[secretSyncRecordDigestKey] as? Data else {
            throw SecretSyncCloudKitError.invalidFieldSchema
        }
        let digest: SecretRecordDigest
        do {
            digest = try SecretRecordDigest(bytes: digestBytes)
        } catch {
            throw SecretSyncCloudKitError.invalidFieldSchema
        }
        guard record.recordID.recordName == digestBytes.secretSyncLowercaseHex else {
            throw SecretSyncCloudKitError.invalidRecordIdentity
        }
        return try SecretSyncCloudKitImmutableRecord(
            type: type,
            digest: digest,
            canonicalBytes: canonicalBytes,
            digester: digester
        )
    }

    /// Accept a content-addressed retry only when the existing and retry
    /// records have exactly the same type, identity, digest, and canonical
    /// bytes. A same-name/different-bytes collision always fails closed.
    static func validateSecretSyncImmutableIdempotency(
        existing: CKRecord,
        retry: CKRecord,
        digester: any SecretSyncDigesting
    ) throws {
        let existingValue = try decodeSecretSyncImmutableRecord(existing, digester: digester)
        let retryValue = try decodeSecretSyncImmutableRecord(retry, digester: digester)
        guard existing.recordID == retry.recordID,
              existingValue == retryValue else {
            throw SecretSyncCloudKitError.immutableCollision
        }
    }

    internal static func validateSecretSyncRecordForWrite(
        _ record: CKRecord,
        digester: any SecretSyncDigesting
    ) throws
        -> SecretSyncCloudKitRecordType
    {
        guard let type = SecretSyncCloudKitRecordType(rawValue: record.recordType) else {
            throw SecretSyncCloudKitError.unsupportedRecordType
        }
        if type == .scopeHead {
            _ = try decodeSecretSyncScopeHead(record)
        } else {
            // Raw CKRecord callers cannot bypass content addressing: admission
            // re-runs the injected digest and exact canonical schema checks.
            _ = try decodeSecretSyncImmutableRecord(record, digester: digester)
        }
        return type
    }

    private static func validateSecretSyncImmutableTransportShape(
        _ record: CKRecord,
        type: SecretSyncCloudKitRecordType
    ) throws {
        let allowed = Set([secretSyncCanonicalBytesKey, secretSyncRecordDigestKey])
        guard record.recordID.zoneID == SecretSyncCloudKitZones.zoneID(for: type),
              let digest = record[secretSyncRecordDigestKey] as? Data,
              digest.count == SecretRecordDigest.byteCount else {
            throw SecretSyncCloudKitError.invalidFieldSchema
        }
        guard record.recordID.recordName == digest.secretSyncLowercaseHex else {
            throw SecretSyncCloudKitError.invalidRecordIdentity
        }
        guard Set(record.allKeys()) == allowed,
              record.encryptedValues.allKeys().isEmpty,
              record[secretSyncCanonicalBytesKey] is Data else {
            throw SecretSyncCloudKitError.invalidFieldSchema
        }
    }
}
