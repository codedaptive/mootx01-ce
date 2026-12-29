use super::{BitmapFields, RowState, RowStateError};

#[cfg(test)]
mod check_forbidden_combinations_tests;

/// Forbidden combinations per I-22 (cookbook § 2.8 + § 9.5).
///
/// These are bit patterns that are mathematically reachable in
/// the bitmap encoding but semantically incoherent. Every forbidden
/// combination is enumerated here; any combination not listed is legal.
///
/// Adjective bitmap layout (cookbook §2.3 / §2.8): four 6-bit fields per
/// u64: state at bits 0-5, sensitivity at 6-11, exportability at 12-17,
/// trust at 18-23. A 3-bit flags field sits at bits 24-26: bit 24 is
/// state_extension, bit 25 is lineage_clustering, and bit 26 is
/// dreaming_recalc_required (cookbook §2.3).
pub fn check_forbidden_combinations(
    state: RowState,
    fields: BitmapFields,
) -> Result<(), RowStateError> {
    // I-22 (cookbook § 9.5, § 9.9): a secret row can never be
    // exportable. State-independent. Sensitivity bits 6-11 (secret=48),
    // exportability bits 12-17 (public=32). Centralized here (I-25) so the
    // write gate enforces it on every mutation.
    let sensitivity = (fields.adjective >> 6) & 0x3F;
    let exportability = (fields.adjective >> 12) & 0x3F;
    if sensitivity == 48 && exportability == 32 {
        return Err(RowStateError::ViolatesInvariant(
            "I-22: secret row cannot be exportable (sensitivity=secret + exportability=public)"));
    }

    // S-1 (SPEC § 5.2; extends cookbook § 9.5 accepted/verbatim): Accepted ⇒
    // trust is canonical, derived or proposed. Adjective bits 18-23 encode
    // trust (6-bit per cookbook §2.3); canonical = raw 3, derived = raw 4,
    // proposed = raw 5 per cookbook §2.3. The upper bound is TRUST_PROPOSED (raw 5).
    //
    // The admitted set is part of the declared trust scale (raws 0..=6,
    // AUDIT_TRUST_VALUES in audit_gate/audit_values.rs). Raws 0-2 (verbatim, observed,
    // imported) are below canonical. Ambient (raw 6) is declared (cookbook
    // §2.6) but refused (SPEC § 5.2). Raws 7..=63 (cookbook §2.3) are not `Trust`
    // cases, so a plain `>= 3` test would admit them; the upper bound refuses them.
    if state == RowState::Accepted {
        // Trust.proposed raw. Mirrors Swift AuditTrust.proposed.rawValue and
        // LocusKit Trust.proposed; no shared trust enum exists in this port.
        const TRUST_PROPOSED: u64 = 5;
        let trust = (fields.adjective >> 18) & 0x3F;
        if !(3..=TRUST_PROPOSED).contains(&trust) {
            return Err(RowStateError::ViolatesInvariant(
                "S-1: accepted row must have trust canonical, derived or proposed"));
        }
    }

    // S-2 (SPEC § 5.2; state codes cookbook § 2.3): Withdrawn / Rejected encode
    // distinct state values; assert defensively against corrupted input.
    // Adjective bits 0-5 encode state per §2.3 scale-gapped layout:
    // withdrawn=18, rejected=32.
    if state == RowState::Withdrawn || state == RowState::Rejected {
        let raw = (fields.adjective & 0x3F) as u8;
        if state == RowState::Withdrawn && raw != RowState::Withdrawn as u8 {
            return Err(RowStateError::ViolatesInvariant(
                "S-2: withdrawn state must encode state=18"));
        }
        if state == RowState::Rejected && raw != RowState::Rejected as u8 {
            return Err(RowStateError::ViolatesInvariant(
                "S-2: rejected state must encode state=32"));
        }
    }

    // S-3 (cookbook § 9.3, § 9.4): Accepted MUST NOT transition to Tombstoned —
    // enforced by the § 9 lifecycle table (no Accepted → Tombstoned edge); no
    // field-level invariant to check. The standalone expunge() verb in
    // verbs/substrate/substrate_impl.rs also checks for Accepted at the top.

    // S-4 (SPEC § 5.2): Accepted ⇒ sensitivity ≤ Elevated.
    // Adjective bits 6-11 encode sensitivity (6-bit per §2.3);
    // Elevated = raw 16 per the §2.8 verification table. Raw 16 is the
    // elevated entry of AUDIT_SENSITIVITY_VALUES in audit_gate/audit_values.rs.
    if state == RowState::Accepted {
        let sens = (fields.adjective >> 6) & 0x3F;
        if sens > 16 {
            return Err(RowStateError::ViolatesInvariant(
                "S-4: accepted row must have sensitivity <= elevated"));
        }
    }

    // S-5: cookbook § 9.5 sets no invariant on a tombstoned row's flag bits.
    // dreaming_recalc_required (adjective bit 26, cookbook § 2.3) is a
    // liveness worklist marker that LocusKit's expunge sets; no drain clears
    // it (Known divergence, BUG K-628), so it is not checked at mutation time.
    // Bitmaps are audit substrate and persist through tombstone; expunge sets
    // the content blob to nil and leaves the metadata in place.
    // The tombstone gate is a § 9 lifecycle table edge, not a field check;
    // S-3 (SPEC § 5.2) is also enforced by the § 10 table and expunge().
    // S-1, S-2 and S-4 are applied above.

    Ok(())
}
