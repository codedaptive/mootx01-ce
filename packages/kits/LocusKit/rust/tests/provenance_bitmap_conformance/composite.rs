// codechi:test zit
//! All six provenance axes in one bitmap.

use locus_kit::provenance::Channel;
use locus_kit::provenance::Confidence;
use locus_kit::provenance::Confirmation;
use locus_kit::provenance::EnrichmentStatus;
use locus_kit::provenance::Sensitivity;
use locus_kit::provenance::SourceType;

// ============================================================
// Full composite — all six axes simultaneously
// ============================================================

#[test]
fn composite_provenance_roundtrip() {
    let raw: i64 = SourceType::Observed.raw_value()
        | (Channel::McpAgent.raw_value() << 6)
        | (Confirmation::UserConfirmed.raw_value() << 18)
        | (Confidence::High.raw_value() << 24)
        | (Sensitivity::Elevated.raw_value() << 30)
        | (EnrichmentStatus::QidCompleted.raw_value() << 36);

    assert_eq!(SourceType::from_raw(raw & 0x3F), SourceType::Observed);
    assert_eq!(Channel::from_raw((raw >> 6) & 0x3F), Channel::McpAgent);
    assert_eq!(
        Confirmation::from_raw((raw >> 18) & 0x3F),
        Confirmation::UserConfirmed
    );
    assert_eq!(Confidence::from_raw((raw >> 24) & 0x3F), Confidence::High);
    assert_eq!(
        Sensitivity::from_raw((raw >> 30) & 0x3F),
        Sensitivity::Elevated
    );
    assert_eq!(
        EnrichmentStatus::from_raw((raw >> 36) & 0x3F),
        EnrichmentStatus::QidCompleted
    );
}
