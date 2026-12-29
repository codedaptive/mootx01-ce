// macOS-only, as the rest of the daemon contract: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import AriaMCPWire
import ServingLib
import Foundation

extension DaemonCompatibilityPolicy {

    /// Judge one descriptor and its schema-3 companion vector.
    ///
    /// Calls the base `evaluate(_:)` first; if that returns `.compatible`, applies
    /// the 4-axis version-vector check:
    ///
    /// 1. **Vector presence**: nil vector on a schema-3 descriptor → `.invalidDescriptor(.missingVersionVector)`.
    /// 2. **Management overlap**: `v.managementRevisionMinimum ≤ managementRevision ≤ v.managementRevisionMaximum` —
    ///    failure → `.vectorIncompatible(.keepOwnerNoOverlap)`.
    /// 3. **Data-plane overlap**: `v.dataPlaneRevisionMinimum ≤ UInt64(contractRevision) ≤ v.dataPlaneRevisionMaximum` —
    ///    failure → `.vectorIncompatible(.updateApp)`.
    /// 4. **Release generation**: `v.providerReleaseGeneration > 0` —
    ///    failure → `.vectorIncompatible(.generationDowngrade)`.
    ///
    /// Estate schema is NOT checked at connect time — that check belongs to the
    /// takeover coordinator, which knows the live estate schema.
    ///
    /// **Security note:** `v.migrationTargetSchema` and `v.capabilityRevisions`
    /// are NOT evaluated here and MUST NOT be used as decision inputs. They have
    /// no MAC coverage yet, so consuming them would let an attacker carry a forged
    /// value through the unauthenticated portion of the wire record.
    ///
    /// - Parameters:
    ///   - descriptor: The record to judge.
    ///   - vector: The companion version vector, or nil when absent.
    /// - Returns: `.compatible`, the first structural gate that closed, or a
    ///   vector axis verdict.
    public func evaluate(_ descriptor: DaemonDescriptor, vector: ProviderVersionVector?) -> DaemonCompatibility {
        let base = evaluate(descriptor)
        guard base == .compatible else { return base }
        guard let v = vector else {
            return .invalidDescriptor(.missingVersionVector)
        }
        // Management revision overlap: this client's managementRevision must fall
        // within the provider's declared management revision range.
        guard v.managementRevisionMinimum <= managementRevision,
              managementRevision <= v.managementRevisionMaximum else {
            return .vectorIncompatible(.keepOwnerNoOverlap)
        }
        // Data-plane revision overlap: the contract revision (UInt64 for comparison)
        // must fall within the provider's data-plane revision range.
        let contractRev = UInt64(contractRevision)
        guard v.dataPlaneRevisionMinimum <= contractRev,
              contractRev <= v.dataPlaneRevisionMaximum else {
            return .vectorIncompatible(.updateApp)
        }
        // Release generation must be non-zero. A generation of 0 is the sentinel for
        // a provider that predates the version vector, or a downgrade to one.
        guard v.providerReleaseGeneration > 0 else {
            return .vectorIncompatible(.generationDowngrade)
        }
        return .compatible
    }

    /// Judge a descriptor against both a generation pair and a schema-3 version vector.
    ///
    /// Convenience overload combining the generation monotonicity check with the
    /// 4-axis vector check. Calls `evaluate(_:lastCredentialGeneration:lastDescriptorGeneration:)`
    /// first; if that returns `.compatible`, applies the vector check via `evaluate(_:vector:)`.
    ///
    /// - Parameters:
    ///   - descriptor: The record to judge.
    ///   - vector: The companion version vector, or nil when absent.
    ///   - lastCredentialGeneration: Highest credential generation seen, if any.
    ///   - lastDescriptorGeneration: Highest descriptor generation seen, if any.
    public func evaluate(
        _ descriptor: DaemonDescriptor,
        vector: ProviderVersionVector?,
        lastCredentialGeneration: UInt64?,
        lastDescriptorGeneration: UInt64?
    ) -> DaemonCompatibility {
        let generationResult = evaluate(
            descriptor,
            lastCredentialGeneration: lastCredentialGeneration,
            lastDescriptorGeneration: lastDescriptorGeneration
        )
        guard generationResult == .compatible else { return generationResult }
        return evaluate(descriptor, vector: vector)
    }
}

#endif // os(macOS)
