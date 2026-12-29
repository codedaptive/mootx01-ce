import Foundation
import AriaMCP
import ServingLib

// MARK: - VersionVectorEvaluator

/// Deterministic 7-step coexistence compatibility evaluator.
///
/// The evaluator is a pure function — no side effects, no state.  It receives the
/// authenticated owner descriptor + vector and the candidate descriptor + vector
/// and applies the design's ordered compatibility policy exactly once, returning
/// a single `VersionCompatibilityVerdict`.
///
/// **Step order (FROZEN — must not reorder; design doc §Deterministic evaluation order):**
/// 1. Authenticate: confirm both descriptors carry valid structural fields.
///    (The caller is responsible for MAC verification before calling here;
///    the evaluator trusts that the descriptors have been authenticated.)
/// 2. Reject candidate release-generation downgrade.
/// 3. Negotiate the management revision or retain the owner if no overlap exists.
/// 4. Prove the candidate can open the current estate schema.
/// 5. Evaluate the requesting client's data-plane and capability requirements.
///    (The data-plane check passes when ranges overlap;
///    capabilityRevisions is currently empty, so no per-capability gate applies.)
/// 6. Apply the provider preference (caller's responsibility post-verdict).
/// 7. Execute the lease-based handover (caller's responsibility post-verdict).
///
/// Steps 6 and 7 are caller responsibilities — the evaluator only covers steps 1–5.
public enum VersionVectorEvaluator {

    /// Evaluate coexistence compatibility for a schema-3 owner and schema-3 candidate.
    ///
    /// - Parameters:
    ///   - ownerDescriptor:      The authenticated descriptor of the running provider.
    ///   - ownerVector:          The version vector from the running provider's descriptor.
    ///   - candidateDescriptor:  The authenticated descriptor of the replacement candidate.
    ///   - candidateVector:      The version vector from the candidate's descriptor.
    ///   - currentEstateSchema:  The estate's current schema version (from `EstateReadyProof`).
    /// - Returns: A `VersionCompatibilityVerdict`.
    public static func evaluate(
        ownerDescriptor: FirstPartyDescriptor,
        ownerVector: ProviderVersionVector,
        candidateDescriptor: FirstPartyDescriptor,
        candidateVector: ProviderVersionVector,
        currentEstateSchema: UInt64
    ) -> VersionCompatibilityVerdict {
        // Step 2: Reject release-generation downgrade.  A higher generation is
        // NECESSARY for replacement — never sufficient.  Equality is acceptable
        // (same-generation replacement is allowed through the preference policy).
        if candidateVector.providerReleaseGeneration < ownerVector.providerReleaseGeneration {
            return .generationDowngrade
        }

        // Step 3: Negotiate management revision.  The selected revision is the
        // highest mutual revision.  No overlap ⇒ retain the running owner.
        let managementOverlap = max(ownerVector.managementRevisionMinimum, candidateVector.managementRevisionMinimum)
            <= min(ownerVector.managementRevisionMaximum, candidateVector.managementRevisionMaximum)
        if !managementOverlap {
            return .keepOwnerNoOverlap
        }

        // Step 4: Prove the candidate can open the current estate schema.
        // The candidate's supported schema range must include the currentEstateSchema.
        // A non-nil migrationTargetSchema means the candidate can perform a forward
        // migration to that schema — but only to that one target, and the caller
        // must authorise it explicitly.  migrationTargetSchema is currently always
        // nil, so the plain range check is the sole gate.
        let candidateCanRead = candidateVector.estateSchemaMinimum <= currentEstateSchema
            && currentEstateSchema <= candidateVector.estateSchemaMaximum
        if !candidateCanRead {
            return .candidateCannotReadEstate
        }

        // Step 5: Data-plane compatibility.  The two data-plane ranges must
        // overlap for the client to communicate with the candidate provider.
        // (No per-capability revision gate: capabilityRevisions is currently empty.)
        let dataPlaneOverlap = max(ownerVector.dataPlaneRevisionMinimum, candidateVector.dataPlaneRevisionMinimum)
            <= min(ownerVector.dataPlaneRevisionMaximum, candidateVector.dataPlaneRevisionMaximum)
        if !dataPlaneOverlap {
            // The running provider is still healthy for other clients; this candidate
            // is reporting update-required.  The verdict is updateApp because
            // data-plane incompatibility most often means the candidate lags behind the
            // running owner's implemented revision.
            return .updateApp
        }

        // Steps 6–7: Preference and lease handover are caller responsibilities.
        // The evaluator's job is complete.
        return .compatible
    }

    /// Evaluate when the candidate is a schema-2 (legacy) descriptor.
    ///
    /// A schema-2 candidate is never eligible for automated takeover regardless of
    /// any other field value.  The caller should detect this via
    /// `ProviderVersionVector.isLegacyDescriptor` before calling `evaluate`.
    ///
    /// - Parameters:
    ///   - ownerDescriptor: The running owner's authenticated descriptor (unused in the
    ///     verdict decision, included so the caller doesn't need a separate branch).
    ///   - ownerVector:     The running owner's version vector.
    /// - Returns: `.legacyNotEligibleForAutomatedTakeover` always.
    public static func evaluateLegacyCandidate(
        ownerDescriptor: FirstPartyDescriptor,
        ownerVector: ProviderVersionVector
    ) -> VersionCompatibilityVerdict {
        // The owner fields are accepted but unused: a schema-2 candidate is never
        // eligible for automated takeover, irrespective of owner state.
        _ = ownerDescriptor
        _ = ownerVector
        return .legacyNotEligibleForAutomatedTakeover
    }
}
