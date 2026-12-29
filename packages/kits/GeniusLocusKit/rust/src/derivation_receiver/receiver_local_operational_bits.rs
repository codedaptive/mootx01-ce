//! `RECEIVER_LOCAL_OPERATIONAL_BITS`: the operational bits a receiver does not compare.



/// Operational bits a receiver does not compare: bit 14 (span vectors, a
/// derived signal each device keeps for itself and that sync clears on
/// arrival), bit 15 (the review state, which belongs to each device and which a
/// refresh never writes) and bits 17-36 (the filed-access floor, which each
/// device records for itself on arrival and on its first re-grade,
/// `KGFact::ACCESS_FLOOR_MASK`).
pub(crate) const RECEIVER_LOCAL_OPERATIONAL_BITS: i64 = locus_kit::kg_fact::KGFact::FACT_VECTORS_INDEXED_FLAG
    | locus_kit::kg_fact::KGFact::PROVISIONAL_MASK
    | locus_kit::kg_fact::KGFact::ACCESS_FLOOR_MASK;
