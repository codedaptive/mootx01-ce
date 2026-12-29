// brain/fact_qualification_workflow/source_access.rs — the source drawer's
// access posture for the judge's sensitivity gate.

use locus_kit::drawer::Drawer;

/// The source drawer's access posture for the judge's sensitivity gate
/// (`FactSourceAccess`): its adjective sensitivity (bits 6-11) and
/// exportability (bits 12-17) and its capture-time sensitivity (provenance
/// bits 30-35) as raw values, and whether it is vault-class: operational bit 30
/// (`Drawer::is_vault_class`), which vault import writes, or LocusKit's
/// vault-import rule (`Drawer::is_vault_sourced`), so an unmarked vault
/// drawer (synced from an older peer, imported before the upgrade step ran, or
/// on a PostgreSQL estate, which gets no repair step) is refused too (ruling
/// R1 A). Bit 18, the reserved locked zone, is not read. The raw fields, not the adjective accessors: an
/// accessor decodes an unknown sensitivity raw as secret (and an unknown
/// exportability raw as private), so the raw value is lost. FactExtractionKit
/// decides on the raw value and admits only 0 and 16 as sensitivity, so a
/// value it does not know is refused.
pub(crate) fn source_access(drawer:&Drawer)->fact_extraction_kit::FactSourceAccess {
    fact_extraction_kit::FactSourceAccess {
        sensitivity:(drawer.adjective_bitmap >> 6) & 0x3F,
        exportability:(drawer.adjective_bitmap >> 12) & 0x3F,
        provenance_sensitivity:(drawer.provenance >> 30) & 0x3F,
        vault_class:drawer.is_vault_sourced(),
    }
}
