use super::*;

impl KGExtractorClass {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from the low 4 bits. Returns `Manual` for unrecognised
    /// raw values (raws 6–15 reserved). Surfacing an unknown future-
    /// version extractor as "human-asserted" makes the fact look more
    /// trustworthy than it should — which is the failure mode we
    /// want: forces a review pass rather than silently downgrading.
    pub fn from_raw(v: i64) -> KGExtractorClass {
        match v {
            0 => KGExtractorClass::Manual,
            1 => KGExtractorClass::FoundationModel,
            2 => KGExtractorClass::SpecializedModel,
            3 => KGExtractorClass::RulesBased,
            4 => KGExtractorClass::ImportedKG,
            5 => KGExtractorClass::Federated,
            _ => KGExtractorClass::Manual,
        }
    }
}
