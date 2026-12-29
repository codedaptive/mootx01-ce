import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Provenance bitmap value types per cookbook §2.5
/// and §2.8 (verification table).
///
/// The provenance bitmap is the third of three Int64 columns each
/// drawer row carries (the first being `adjectiveBitmap` per §2.3, the
/// second `operationalBitmap` per §2.4, and this one per §2.5). Where
/// adjective is cross-noun and operational is per-noun-mechanical,
/// provenance records HOW the row came into being and HOW it has been
/// reviewed since.
///
/// Provenance bitmap layout (cookbook §2.5, low-to-high):
///
/// ```
/// bits 0–5    source_type            (contiguous, 10 cases at raw 0…9)
/// bits 6–11   channel                (contiguous with gaps)
/// bits 12–17  capture_channel        (mirrors operational §2.4)
/// bits 18–23  confirmation           (contiguous, 5 cases at raw 0…4)
/// bits 24–29  confidence             (scale-gapped, 0/16/32/48/56)
/// bits 30–35  sensitivity_at_capture (scale-gapped, mirrors adjective sensitivity)
/// bits 36–41  enrichment_status      (contiguous, 5 cases at raw 0…4)
/// bits 42–63 reserved
/// ```

// MARK: - SourceType (cookbook §2.5 bits 0-5)

/// Source type axis of provenance — how the content originated.
/// Lives in bits 0–5 of the drawer's `provenance` bitmap (6 bits per
/// cookbook §2.5).
///
/// Contiguous encoding: raw values 0–9 are assigned; 10–63 are reserved.
public enum SourceType: Int, Sendable, Codable {
    /// Raw 0 — content supplied by the user directly. Default fallback.
    case user = 0
    /// Raw 1 — substrate observed the content (sensor, daemon, etc.).
    case observed = 1
    /// Raw 2 — imported from an external corpus or file.
    case imported = 2
    /// Raw 3 — substrate-blessed canonical reference.
    case canonical = 3
    /// Raw 4 — derived from existing content via substrate inference.
    case derived = 4
    /// Raw 5 — aggregated across estate boundary (§7.4).
    case federationAggregate = 5
    /// Raw 6 — aggregated across tier.
    case tierAggregate = 6
    /// Raw 7 — paired-estate content.
    case pairedEstate = 7
    /// Raw 8 — AmbientSample noun type (§2.5).
    case ambient = 8
    /// Raw 9 — actuator-originated content.
    case actuator = 9
}

// MARK: - CaptureChannel (cookbook §2.5 bits 12-17, mirrored from operational §2.4)
//
// CaptureChannel is defined in DrawerOperational.swift; cookbook §2.5
// says these bits "mirror" the operational §2.4 capture_channel field,
// so the same enum is used here. The provenance bitmap stores its own
// independent copy of the capture channel that was active when the
// drawer was filed — the operational bitmap's value can drift through
// the row's lifecycle (e.g., a captured drawer is later re-channeled),
// but the provenance record locks in the original.
