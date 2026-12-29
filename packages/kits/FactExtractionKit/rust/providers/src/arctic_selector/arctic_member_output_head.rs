use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ArcticMemberOutputHead {
    pub name: String,
    #[serde(deserialize_with = "fact_extraction_kit::integral_i64")]
    pub width: i64,
    #[serde(deserialize_with = "integral_pair")]
    pub columns: [i64; 2],
}

#[derive(Deserialize)]
struct Integral(#[serde(deserialize_with = "fact_extraction_kit::integral_i64")] i64);

fn integral_pair<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<[i64; 2], D::Error> {
    let [Integral(start), Integral(end)] = <[Integral; 2]>::deserialize(deserializer)?;
    Ok([start, end])
}
