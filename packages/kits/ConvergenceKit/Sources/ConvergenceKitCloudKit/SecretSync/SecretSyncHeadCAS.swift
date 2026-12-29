import CloudKit
import ConvergenceKit
import Foundation
import SubstrateTypes

/// The sole writer of `SSScopeHeadV1`.
///
/// Every replacement starts from the exact fetched `CKRecord`, preserving its
/// server change tag, and crosses the atomic conditional-write seam
/// (`modifySecretSyncRecords`). This actor never merges fields and never treats
/// record presence as authority.
public actor SecretSyncHeadCAS {
    let database: any CloudKitDatabaseProtocol
    let digester: any SecretSyncDigesting
    private let recoveryTimeSource: @Sendable () -> UInt64
    private var cancelledRecoveryCapabilities:
        Set<SecretRecoveryPublicationCapability> = []
    private var consumedRecoveryCapabilities:
        Set<SecretRecoveryPublicationCapability> = []

    public init(
        database: any CloudKitDatabaseProtocol,
        digester: any SecretSyncDigesting
    ) {
        self.database = database
        self.digester = digester
        // Recovery authorization timestamps are Unix wall-time milliseconds.
        // The production authority therefore trusts the platform wall clock;
        // privileged clock rollback remains outside this threat model.
        self.recoveryTimeSource = {
            let milliseconds = EpochMillis.from(Date())
            return milliseconds > 0 ? UInt64(milliseconds) : 0
        }
    }

    init(
        database: any CloudKitDatabaseProtocol,
        digester: any SecretSyncDigesting,
        recoveryTimeSource: @escaping @Sendable () -> UInt64
    ) {
        self.database = database
        self.digester = digester
        self.recoveryTimeSource = recoveryTimeSource
    }

    public func currentHead(
        for scopeID: SecretScopeID
    ) async throws -> SecretPolicyStoreHead? {
        let id = Self.recordID(for: scopeID)
        let results: [CKRecord.ID: Result<CKRecord, any Error>]
        do {
            results = try await database.fetch(withRecordIDs: [id])
        } catch {
            throw SecretSyncHeadCASError.transportFailure
        }
        guard Set(results.keys) == [id], let result = results[id] else {
            throw SecretSyncHeadCASError.incompleteFetchResults
        }
        switch result {
        case .success(let record):
            return try Self.storeHead(from: record)
        case .failure(let error):
            if let cloudError = error as? CKError, cloudError.code == .unknownItem {
                return nil
            }
            throw SecretSyncHeadCASError.transportFailure
        }
    }

    func cancelRecoveryAdvance(
        _ precondition: SecretPolicyAdvancePrecondition
    ) -> SecretRecoveryAdvanceCancellationResult {
        guard let capability = precondition.recoveryPublicationCapability else {
            return .notRecovery
        }
        guard !consumedRecoveryCapabilities.contains(capability) else {
            return .tooLate
        }
        cancelledRecoveryCapabilities.insert(capability)
        return .cancelled
    }

    func admitRecoveryPublicationIfNeeded(
        _ precondition: SecretPolicyAdvancePrecondition
    ) throws {
        guard let capability = precondition.recoveryPublicationCapability else {
            return
        }
        guard let authorization = precondition.candidateEntry.records
                .recoveryAuthorization,
              capability.matches(
                  authorization: authorization,
                  candidateHead: precondition.candidateHead
              )
        else {
            throw SecretSyncHeadCASError.recoveryCapabilityMismatch
        }
        let nowMilliseconds = recoveryTimeSource()
        guard nowMilliseconds >= capability.issuedAtMilliseconds else {
            throw SecretSyncHeadCASError.recoveryAuthorizationNotYetValid
        }
        guard nowMilliseconds < capability.expiresAtMilliseconds else {
            throw SecretSyncHeadCASError.recoveryAuthorizationExpired
        }
        guard !cancelledRecoveryCapabilities.contains(capability) else {
            throw SecretSyncHeadCASError.recoveryPublicationCancelled
        }
        guard consumedRecoveryCapabilities.insert(capability).inserted else {
            throw SecretSyncHeadCASError.recoveryCapabilityConsumed
        }
    }

    static func recordID(for scopeID: SecretScopeID) -> CKRecord.ID {
        var uuid = scopeID.rawValue.uuid
        let bytes = withUnsafeBytes(of: &uuid) { Data($0) }
        return CKRecord.ID(
            recordName: bytes.secretSyncLowercaseHex,
            zoneID: SecretSyncCloudKitZones.controlZoneID
        )
    }

    static func storeHead(from record: CKRecord) throws -> SecretPolicyStoreHead {
        let value: SecretSyncCloudKitScopeHead
        do {
            value = try CKRecordMapping.decodeSecretSyncScopeHead(record)
        } catch {
            throw SecretSyncHeadCASError.invalidHead
        }
        return try SecretPolicyStoreHead(
            scopeID: value.scopeID,
            policyEpoch: value.policyEpoch,
            commitDigest: value.headCommitDigest,
            policyDigest: value.policyDigest
        )
    }
}
