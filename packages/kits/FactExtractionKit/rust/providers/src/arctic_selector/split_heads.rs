use fact_extraction_kit::FactExtractionError;
use std::collections::BTreeMap;

type Scores = BTreeMap<String, f64>;

pub(crate) fn split_heads(
    mut heads: BTreeMap<String, Scores>,
) -> Result<(Scores, BTreeMap<String, Scores>), FactExtractionError> {
    let categories =
        heads.remove("categories").ok_or_else(|| FactExtractionError::InferenceFailed("missing categories".into()))?;
    let variants = heads
        .into_iter()
        .filter_map(|(name, scores)| name.strip_prefix("variant__").map(|template| (template.to_string(), scores)))
        .collect();
    Ok((categories, variants))
}

#[cfg(test)]
#[path = "split_heads_tests.rs"]
mod tests;
