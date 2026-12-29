// brain/fact_extraction_duty/fact_operational_bitmap.rs — the operational
// bitmap of an extracted fact.

use fact_extraction_kit::contract::{FactAssertionKind, FactExtractorKind};
use locus_kit::kg_fact_operational::{KGAssertionKind, KGConfidenceBand, KGExtractorClass};
use substrate_kernel::bit_field;

/// The operational bitmap of an extracted fact: extractor class, assertion
/// kind, confidence band, provisional, and bit 16 when the Jev judge decided
/// it (`judge_source`).
pub(crate) fn fact_operational_bitmap(
    kind: FactExtractorKind,
    assertion: FactAssertionKind,
    confidence: f64,
    judge_source: fact_extraction_kit::FactJudgeSource,
) -> i64 {
    let extractor = match kind {
        FactExtractorKind::FoundationModel => KGExtractorClass::FoundationModel,
        FactExtractorKind::SpecializedModel => KGExtractorClass::SpecializedModel,
    };
    let assertion = match assertion {
        FactAssertionKind::Asserted => KGAssertionKind::Asserted,
        FactAssertionKind::Inferred => KGAssertionKind::Inferred,
        FactAssertionKind::Hypothesized => KGAssertionKind::Hypothesized,
    };
    let band = if confidence >= 0.95 {
        KGConfidenceBand::Certain
    } else if confidence >= 0.80 {
        KGConfidenceBand::High
    } else if confidence >= 0.60 {
        KGConfidenceBand::Medium
    } else {
        KGConfidenceBand::Low
    };
    let mut bitmap = 0;
    bitmap = bit_field::write_field(extractor.raw_value(), bitmap, 0, 4);
    bitmap = bit_field::write_field(assertion.raw_value(), bitmap, 4, 3);
    bitmap = bit_field::write_field(band.raw_value(), bitmap, 10, 3);
    // Which judge decided the fact (KGFact bit 16), so audits and the truth
    // score can separate Jev-judged facts from on-device ones.
    if judge_source == fact_extraction_kit::FactJudgeSource::Jev {
        bitmap |= locus_kit::kg_fact::KGFact::JUDGED_BY_JEV_MASK;
    }
    // Every extracted fact is stored provisional (contract 2.0.0 C17): the
    // user accepts or declines it. Manual facts never pass through here.
    bitmap | locus_kit::kg_fact::KGFact::PROVISIONAL_MASK
}
