import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Enforces the constitutional forbidden combination per cookbook
/// §9.5 (safety invariants) and the §2.8 verification table.
///
/// The forbidden combination is:
///   sensitivity = secret  (`AdjectiveSensitivity.secret`, raw 48, bits 6–11)
///   AND
///   exportability = public (`AdjectiveExportability.public_`,
///                           raw 32, bits 12–17)
///
/// Storage can represent the combination; the verb layer must not
/// produce it. `AuditGate.admit` enforces I-22 on gated row writes
/// (drawer/fact state and adjective mutations), through
/// `ForbiddenCombinations.check` in SubstrateLib.
///
/// `DrawerStore.updateTunnelAdjBitmap` does not call the gate. It checks the
/// supplied bitmap with `FactSourceRegrade.unfileableAccess`, preserves the
/// stored sensitivity floor, and calls `DrawerStore.stampedTunnel`. That
/// helper checks the bitmap before and after applying the endpoint
/// sensitivity floor. These checks reject undeclared sensitivity/trust
/// values and secret+public with `LocusKitError.invalidContent` before
/// `RowStore.update`.
///
/// No production path calls this validator; `validate` is a standalone
/// utility for callers outside the gate (e.g. targeted unit tests).
///
/// The validator does not import the `AdjectiveSensitivity` or
/// `AdjectiveExportability` enums. The shifts and raw values in this file
/// are hand-derived from those enums' `rawValue`s so future
/// changes to the enum cases (renaming `public_` to a non-keyword
/// alias, adding intermediate tiers between `restricted` and
/// `secret`) cannot silently shift this check. The numeric encoding
/// at bits 6–11 (sensitivity) and 12–17 (exportability) is the
/// contract; the enum names are documentation.
public enum ForbiddenCombinationValidator {

    // MARK: - Forbidden field values (cookbook §2.3)
    //
    // The checks extract each field via `BitField` and compare it to the
    // cookbook-spec'd raw directly: sensitivity=secret is raw 48 at bits
    // 6–11; exportability=public is raw 32 at bits 12–17.

    // MARK: - Public API

    /// Validate that `bitmap` does not encode a forbidden combination.
    /// Throws `LocusKitError.disciplineViolation` if it does, with
    /// `from` set to the sensitivity raw value (bits 6–11) and `to`
    /// set to the exportability raw value (bits 12–17). The
    /// `from`/`to` field reuse is the same pattern `DrawerStateValidator`
    /// uses to keep `LocusKitError` independent of the typed enums.
    ///
    /// - Parameter bitmap: the full `adjectiveBitmap` value about to
    ///   be written. The validator only inspects bits 6–17; state
    ///   bits (0–5) and trust bits (18–23) are ignored.
    public static func validate(_ bitmap: Int64) throws {
        if isSecretAndExportable(bitmap) {
            throw LocusKitError.disciplineViolation(
                // Cookbook §2.3 sensitivity (bits 6-11) + exportability (bits 12-17).
                from: Int(BitField.extractField(bitmap, shift: 6, width: 6)),
                to:   Int(BitField.extractField(bitmap, shift: 12, width: 6)),
                reason: "forbidden combination: sensitivity=secret AND " +
                        "exportability=exportable (spec I-3, § 6.6)"
            )
        }
    }

    // MARK: - Private checks

    /// True when `bitmap` encodes both `secret` in bits 6–11 and
    /// `public` in bits 12–17. Other bits are not inspected.
    private static func isSecretAndExportable(_ bitmap: Int64) -> Bool {
        // Each field is extracted via BitField and compared to its cookbook
        // raw: sensitivity=secret is raw 48 at bits 6–11; exportability=public
        // is raw 32 at bits 12–17 (cookbook §2.3).
        let sensitivity = BitField.extractField(bitmap, shift: 6, width: 6)
        let exportability = BitField.extractField(bitmap, shift: 12, width: 6)
        return sensitivity == 48 && exportability == 32
    }
}
