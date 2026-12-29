// SecretSyncCloudKitImmutableRecord.swift
//
// A validated immutable SecretSync record ready for CloudKit transport.

import ConvergenceKit
import Foundation

/// Validated immutable SecretSync record ready for CloudKit transport.
public struct SecretSyncCloudKitImmutableRecord: Sendable, Equatable {
    /// CloudKit caps non-asset record data at 1 MB. The canonical payload is
    /// capped at 900 KB so its 32-byte digest, field framing, record metadata,
    /// and future compatible system overhead cannot cross that hard limit.
    static let maximumCanonicalByteCount = 900_000

    public let type: SecretSyncCloudKitRecordType
    public let digest: SecretRecordDigest
    public let canonicalBytes: Data

    /// Validate domain, exact canonical field schema, and digest before the
    /// bytes may cross the CloudKit boundary.
    public init(
        type: SecretSyncCloudKitRecordType,
        digest: SecretRecordDigest,
        canonicalBytes: Data,
        digester: any SecretSyncDigesting
    ) throws {
        guard type.isImmutable, let domain = type.canonicalDomain else {
            throw SecretSyncCloudKitError.unsupportedRecordType
        }
        guard canonicalBytes.count <= Self.maximumCanonicalByteCount else {
            throw SecretSyncCloudKitError.recordTooLarge
        }
        let computed: SecretRecordDigest
        do {
            computed = try digester.digest(canonicalBytes: canonicalBytes)
        } catch {
            throw SecretSyncCloudKitError.digestComputationFailed
        }
        guard computed == digest else {
            throw SecretSyncCloudKitError.digestMismatch
        }
        do {
            let document = try SecretSyncCanonicalEncoding.decode(
                canonicalBytes,
                expectedDomain: domain
            )
            try SecretSyncCloudKitCanonicalSchema.validate(document, as: type)
        } catch let error as SecretSyncCloudKitError {
            throw error
        } catch {
            throw SecretSyncCloudKitError.canonicalSchemaViolation
        }
        self.type = type
        self.digest = digest
        self.canonicalBytes = canonicalBytes
    }
}
