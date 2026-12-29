/// Source type axis — how the content originated.
/// Lives in bits 0–5 of the drawer's `provenance` bitmap (6 bits, 64
/// values; 10 used, 54 reserved). Per cookbook §2.5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum SourceType {
    /// Raw 0 — content supplied by the user directly. Default fallback.
    User = 0,
    /// Raw 1 — substrate observed the content.
    Observed = 1,
    /// Raw 2 — imported from an external corpus or file.
    Imported = 2,
    /// Raw 3 — substrate-blessed canonical reference.
    Canonical = 3,
    /// Raw 4 — derived from existing content.
    Derived = 4,
    /// Raw 5 — aggregated across estate boundary (§7.4).
    FederationAggregate = 5,
    /// Raw 6 — aggregated across tier (cookbook case 3).
    TierAggregate = 6,
    /// Raw 7 — paired-estate content (cookbook case 1).
    PairedEstate = 7,
    /// Raw 8 — AmbientSample noun type (§2.5).
    Ambient = 8,
    /// Raw 9 — actuator-originated content (cookbook case 2).
    Actuator = 9,
}
