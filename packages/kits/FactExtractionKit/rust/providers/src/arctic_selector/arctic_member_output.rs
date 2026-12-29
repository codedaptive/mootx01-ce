use super::ArcticMemberOutputHead;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ArcticMemberOutput {
    pub name: String,
    #[serde(deserialize_with = "fact_extraction_kit::integral_i64")]
    pub width: i64,
    pub heads: Vec<ArcticMemberOutputHead>,
}
