//! Forbidden adjective-bitmap combination validator.
//!
//! Enforces the constitutional forbidden combination per cookbook §9.5
//! (safety invariants) and the §2.8 verification table.
//!
//! The forbidden combination is:
//!
//!   sensitivity = secret    (`AdjectiveSensitivity::Secret`, raw 48,
//!                            bits 6–11)
//!   AND
//!   exportability = public  (`AdjectiveExportability::Public`,
//!                            raw 32, bits 12–17)
//!
//!
//! Storage can represent the combination; the verb layer must not
//! produce it. `substrate_lib::audit_gate::admit` enforces I-22 on gated row
//! writes (drawer/fact state and adjective mutations), through
//! `row_state::check_forbidden_combinations`.
//!
//! `stamp_tunnel_adjective_bitmap` does not call the gate. It checks the
//! supplied bitmap with `fact_source_regrade::unfileable_access`, preserves
//! the stored sensitivity floor, and calls `stamped_tunnel`. That helper
//! checks the bitmap before and after applying the endpoint sensitivity floor.
//! These checks reject undeclared sensitivity/trust values and secret+public
//! with `LocusKitError::InvalidContent` before `RowStore::update`.
//!
//! No production path calls this module; `validate` is a standalone utility
//! for callers outside the gate (e.g. targeted unit tests).
//!
//! The validator deliberately does not import `AdjectiveSensitivity` or
//! `AdjectiveExportability`. The bit constants below are hand-derived
//! from those enums' shipped raw values so future renames or added
//! intermediate tiers cannot silently shift this check. The numeric
//! encoding at bits 6–11 (sensitivity) and 12–17 (exportability) is
//! the contract; the enum names are documentation.

use crate::error::LocusKitError;
use substrate_kernel::bit_field;

// MARK: - Forbidden field values (cookbook §2.3)
//
// Each field is extracted with `bit_field` and compared to its cookbook raw:
// sensitivity=secret is raw 48 at bits 6-11; exportability=public is raw 32 at bits 12-17.

// MARK: - Public API

/// Validate that `bitmap` does not encode a forbidden combination.
///
/// Returns `LocusKitError::DisciplineViolation` with `from` set to the
/// sensitivity raw value (bits 6–11) and `to` set to the exportability
/// raw value (bits 12–17). The `from` / `to` field reuse is the same
/// pattern `drawer_state_validator` uses to keep `LocusKitError`
/// independent of the typed enums.
///
/// The validator only inspects bits 6–17; state bits (0–5) and trust
/// bits (18–23) are ignored.
pub fn validate(bitmap: i64) -> Result<(), LocusKitError> {
    if is_secret_and_exportable(bitmap) {
        return Err(LocusKitError::DisciplineViolation {
            // Sensitivity (bits 6-11) and exportability (bits 12-17), cookbook §2.3.
            from: bit_field::extract_field(bitmap, 6, 6),
            to: bit_field::extract_field(bitmap, 12, 6),
            reason: "forbidden combination: sensitivity=secret AND \
                     exportability=exportable (spec I-3, § 6.6)"
                .to_string(),
        });
    }
    Ok(())
}

// MARK: - Private checks

/// True when `bitmap` encodes both `secret` in bits 6–11 and
/// `exportable` in bits 12–17. Other bits are not inspected.
fn is_secret_and_exportable(bitmap: i64) -> bool {
    // Each field is extracted and compared to its cookbook raw: sensitivity=secret
    // is raw 48 at bits 6-11; exportability=public is raw 32 at bits 12-17 (cookbook §2.3).
    let sensitivity = bit_field::extract_field(bitmap, 6, 6);
    let exportability = bit_field::extract_field(bitmap, 12, 6);
    sensitivity == 48 && exportability == 32
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests;
