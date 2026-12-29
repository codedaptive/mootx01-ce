import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Operational bitmap value types per cookbook §2.4 (Drawer
/// operational layout, 6-bit floor) and §2.8 (verification table).
///
/// The operational bitmap is the third of three Int64 columns each
/// drawer row carries (the first being `provenance` per cookbook §2.5,
/// the second `adjectiveBitmap` per §2.3, and this one per §2.4).
/// Where the adjective bitmap is cross-noun and gradient-dominant, the
/// operational bitmap is per-noun and empirical-dominant — its layout
/// is specific to `Drawer` and encodes how the content was captured,
/// what kind of content it is, what feature flags apply, plus the
/// state-extension and lineage-clustering flags.
///
/// Drawer operational layout (cookbook §2.4, schema v23):
///
/// ```
/// bits 0–5    capture_channel        (contiguous, 6 cases at raw 0…5)
/// bits 6–11   content_kind           (contiguous, 8 cases at raw 0…7)
/// bits 12–23  feature_flags          (bitset: 10 named bits 12…21, vague_level 22…23)
/// bit  24     state_extension flag
/// bit  25     lineage_clustering flag
/// bit  26     isAnomalous — low-cohesion outlier flag (LOCUSKIT_INTERFACE, Anomalous-flag write primitive)
/// bit  27     spanIndexed — encoder span rows exist for the current content
///             (Encoder Rerank Program)
/// bit  28     factsExtracted — fact extraction settled for the current content
///             under the active recipe (may be zero facts)
/// bit  29     factsRejected — the active recipe rejected the current content;
///             settled (bit 28 is set with it) and queryable as the rejected
///             corpus.
/// bit  30     isVaultClass — captured by vault import; the Jev judge's gate
///             keeps the text on the device (LOCUSKIT_SPEC §
///             operationalBitmap bit 30). Outside
///             the 12–23 region: the capture seam keeps it through `captureMask`
/// bit  31     everAccepted — the drawer was accepted at some point; sticky, so
///             erase stays refused after it leaves accepted (S-3)
/// bit  32     subjectNotSubject — the subject batch could not decode the row;
///             subject debt for no producer until a content write clears it (B-21a)
/// bits 33–63  FREE (bit 63 never)
/// ```
///
/// Fields are 6 bits wide per I-15. Raw values `CaptureChannel.actuator`
/// (raw 5) and `ContentKind.fingerprintOnly` (raw 6, for AmbientSample per
/// cookbook §2.5) are part of this layout, as are the feature flags `isKeystone`
/// (bit 17, §7.2) and `isLockedZone` (bit 18, reserved).
///
/// The pattern matches `Drawer+AdjectiveAccessors.swift` exactly for the named-enum
/// axes — bit-extraction accessors with safe fallbacks for
/// unrecognised raw values (which can happen when a future-version
/// row encodes a case that does not exist in this build). Feature
/// flags differ in shape: bits 12–23 are a non-exclusive set, so
/// `DrawerFeatureFlags` is an `OptionSet` rather than an enum.
///
/// This file holds the layout and `CaptureChannel`; `ContentKind`,
/// `DrawerFeatureFlags` (with its `+UpperBits` and `+Masks` extensions) and
/// the `Drawer+OperationalFields`, `Drawer+VagueTier` and
/// `Drawer+OperationalFlags` extensions each have their own file.

/// Capture channel — how the drawer's content entered the system.
/// Lives in bits 0–5 of `Drawer.operationalBitmap` (6 bits, 64 values;
/// 6 used, 58 reserved). Per cookbook §2.4.
///
/// Contiguous encoding: cases sit at raw values 0…5 in the order the
/// cookbook §2.4 declares them.
public enum CaptureChannel: Int, Sendable, Codable {
    case typed = 0
    case voiced = 1
    case ocr = 2
    /// Reserved for the three VaultKit importers (vault, JSON, palace). A new
    /// writer adds its fixed actor to `VaultImportRule.otherImporters` in the
    /// same change or uses another channel; otherwise the vault-import rule
    /// makes its drawers vault-class for good.
    case importedFile = 3
    case sensor = 4
    case actuator = 5    // cookbook §2.4
}
