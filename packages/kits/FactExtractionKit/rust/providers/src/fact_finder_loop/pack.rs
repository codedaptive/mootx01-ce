//! The packing of blocks into extractor payloads.
use super::fact_finder_loop_payload::{OVERSIZE, OVER_TARGETS};
use super::support::byte_offsets;
use super::{FactFinderLoopBlock, FactFinderLoopParameters, FactFinderLoopPayload, FactFinderLoopWindow, JOINER};
use fact_extraction_kit::FactExtractionError;

/// The payload of `current` and then `block`, all of `block`'s kind.
fn payload<I>(
    text: &str,
    offsets: &[usize],
    current: &[&FactFinderLoopBlock],
    block: &FactFinderLoopBlock,
    parameters: &FactFinderLoopParameters,
    input_tokens: &mut I,
) -> Result<FactFinderLoopPayload, FactExtractionError>
where
    I: FnMut(&str, &str) -> Result<usize, FactExtractionError>,
{
    let members: Vec<&FactFinderLoopBlock> = current.iter().copied().chain([block]).collect();
    let joined =
        members.iter().map(|b| &text[offsets[b.start]..offsets[b.end]]).collect::<Vec<_>>().join(JOINER);
    let tokens = input_tokens(&block.kind, &joined)?;
    let targets = members.iter().map(|b| b.targets).sum::<usize>();
    let mut flags = 0;
    if tokens > parameters.payload_budget {
        flags |= OVERSIZE;
    }
    if targets > parameters.max_targets {
        flags |= OVER_TARGETS;
    }
    Ok(FactFinderLoopPayload {
        kind: block.kind.clone(),
        pieces: members.iter().map(|b| FactFinderLoopWindow { lo: b.lo, hi: b.hi }).collect(),
        text: joined,
        input_tokens: tokens,
        targets,
        flags,
    })
}

/// Next-fit packing of `blocks` in order, one kind per payload. A block that
/// would flag the candidate closes it first; a block flagged alone is emitted
/// alone at once. Nothing is dropped.
pub fn pack<I>(
    text: &str,
    blocks: &[FactFinderLoopBlock],
    parameters: &FactFinderLoopParameters,
    mut input_tokens: I,
) -> Result<Vec<FactFinderLoopPayload>, FactExtractionError>
where
    I: FnMut(&str, &str) -> Result<usize, FactExtractionError>,
{
    let offsets = byte_offsets(text);
    let flagged = |payload: &FactFinderLoopPayload| payload.flags != 0;
    let mut payloads = Vec::new();
    // `candidate` is the payload of `current`, present exactly when `current` is not empty.
    let mut current: Vec<&FactFinderLoopBlock> = Vec::new();
    let mut candidate = None;
    for block in blocks {
        if current.first().is_some_and(|first| first.kind != block.kind) {
            payloads.extend(candidate.take());
            current.clear();
        }
        let mut trial = payload(text, &offsets, &current, block, parameters, &mut input_tokens)?;
        if !current.is_empty() && flagged(&trial) {
            payloads.extend(candidate.take());
            current.clear();
            trial = payload(text, &offsets, &[], block, parameters, &mut input_tokens)?;
        }
        if flagged(&trial) {
            payloads.push(trial);
            continue;
        }
        current.push(block);
        candidate = Some(trial);
    }
    payloads.extend(candidate);
    Ok(payloads)
}
