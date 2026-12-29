//! The whole loop over one memory.
use super::support::checked;
use super::{blocks, first_wave, pack, peaks, shrink, words, FactFinderLoopBlock, FactFinderLoopParameters, FactFinderLoopResult, FactFinderLoopWindow};
use fact_extraction_kit::FactExtractionError;
use std::collections::{BTreeMap, BTreeSet};

/// The whole loop over one memory: words, the first wave, one `score` call
/// for it, peaks, shrink, blocks, the left-out counts, and the packing of the
/// blocks whose kind is not in `left_out_kinds`.
pub fn run<S, F, I>(
    text: &str,
    parameters: &FactFinderLoopParameters,
    left_out_kinds: &BTreeSet<String>,
    mut score: S,
    finder_tokens: F,
    input_tokens: I,
) -> Result<FactFinderLoopResult, FactExtractionError>
where
    S: FnMut(&[FactFinderLoopWindow]) -> Result<Vec<BTreeMap<String, f64>>, FactExtractionError>,
    F: FnMut(&str) -> Result<usize, FactExtractionError>,
    I: FnMut(&str, &str) -> Result<usize, FactExtractionError>,
{
    let words = words(text);
    let first_wave = first_wave(text, &words, parameters.window_tokens, parameters.step_words, finder_tokens)?;
    let scores = checked(score(&first_wave)?, first_wave.len())?;
    let peaks = peaks(&scores, parameters);
    let shrink = shrink(&peaks, &first_wave, parameters, &mut score)?;
    let blocks = blocks(&words, &shrink);
    let mut left_out = BTreeMap::new();
    for block in blocks.iter().filter(|b| left_out_kinds.contains(&b.kind)) {
        *left_out.entry(block.kind.clone()).or_insert(0) += block.targets;
    }
    let packed: Vec<FactFinderLoopBlock> = blocks.iter().filter(|b| !left_out_kinds.contains(&b.kind)).cloned().collect();
    let payloads = pack(text, &packed, parameters, input_tokens)?;
    Ok(FactFinderLoopResult { words, first_wave, peaks, shrink, blocks, left_out, payloads })
}
