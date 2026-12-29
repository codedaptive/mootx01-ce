//   - The audit log lives in PersistenceKit, not as a LocusKit table. Row history
//     is the sealed-event sequence in `audit_log`; LocusKit-tier reads fold it via
//     `AuditLogFold.projectStateAt` (cookbook § 5.3).
//
//   - The bit-range functional indices (state cluster, provenance source and
//     confirmation extracts, operational capture channel) are `generatedColumns`
//     with structured GeneratedExpression bit algebra, then indexed by ordinary
//     IndexDeclaration. No index names an inline "column & mask" SQL expression.
//     The raw SQL in the LocusKitSchema files appears only inside `.custom` migration
//     operations: the two registry CREATE TABLE statements and the v23 repair.
//
//   - Reserve-space discipline. The three Int64 bitmap columns carry documented
//     bit-range headroom. The map below records which ranges are assigned and which
//     are free, so a future flag takes a bit that is already allocated and needs no
//     migration. Each persistent entity table also carries one nullable `.json`
//     `ext` column for attributes with no named column. Current code writes it for
//     tunnels (the review ledger, `TunnelReviewLedger`) and for
//     `fact_extractor_models`, and reads it back on those paths.
//
// Bitmap reservation map (low bit = 0), taken from the layout headers of
// Adjectives.swift, DrawerOperational.swift and Provenance.swift. FREE ranges are
// documented headroom; taking one is a value change, not a migration.
//
//   drawers.adjectiveBitmap (Adjectives.swift)
//     bits 0-5   state (cluster is (state >> 4) & 0x3)
//     bits 6-11  sensitivity
//     bits 12-17 exportability
//     bits 18-23 trust
//     bit  24    state-extension flag
//     bit  25    lineage-clustering flag
//     bit  26    dreaming-recalc-required flag
//     bit  27    sealed flag
//     bits 28-63 FREE
//
//   drawers.operationalBitmap (DrawerOperational.swift)
//     bits 0-5   capture channel
//     bits 6-11  content kind
//     bits 12-21 feature flags (hasAttachments through representedByVague)
//     bits 22-23 vague level
//     bit  24    state-extension flag
//     bit  25    lineage-clustering flag
//     bit  26    isAnomalous
//     bit  27    spanIndexed
//     bit  28    factsExtracted
//     bit  29    factsRejected
//     bit  30    isVaultClass
//     bit  31    everAccepted
//     bits 32-63 FREE
//
//   drawers.provenance (Provenance.swift)
//     bits 0-5   source type
//     bits 6-11  channel
//     bits 12-17 capture channel
//     bits 18-23 confirmation
//     bits 24-29 confidence
//     bits 30-35 sensitivity at capture
//     bits 36-41 enrichment status
//     bits 42-63 FREE
//
// The same headroom convention applies to the tunnel, kg_fact, and diary bitmap
// columns; see each table's comment in its `LocusKitSchema+*Table.swift`.

import Foundation
import SubstrateML
import PersistenceKit

public enum LocusKitSchema {

    /// The kit identifier recorded in PersistenceKit's migrations table.
    public static let kitID = "LocusKit"

    public static let version = 25
}
