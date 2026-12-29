//! The blocks the shrink results of one kind merge into.
use super::{FactFinderLoopBlock, FactFinderLoopShrink, FactFinderLoopWord};

/// One target per shrink result, sorted stably by (kind, start, end); a
/// target of the block's kind starting at or before its end joins it.
pub fn blocks(words: &[FactFinderLoopWord], shrinks: &[FactFinderLoopShrink]) -> Vec<FactFinderLoopBlock> {
    let mut targets: Vec<FactFinderLoopBlock> = shrinks
        .iter()
        .map(|shrink| FactFinderLoopBlock {
            kind: shrink.kind.clone(),
            start: words[shrink.result.lo].start,
            end: words[shrink.result.hi - 1].end,
            lo: shrink.result.lo,
            hi: shrink.result.hi,
            targets: 1,
        })
        .collect();
    targets.sort_by(|a, b| (&a.kind, a.start, a.end).cmp(&(&b.kind, b.start, b.end)));
    let mut out: Vec<FactFinderLoopBlock> = Vec::new();
    for target in targets {
        match out.last_mut() {
            Some(block) if block.kind == target.kind && target.start <= block.end => {
                block.end = block.end.max(target.end);
                block.lo = block.lo.min(target.lo);
                block.hi = block.hi.max(target.hi);
                block.targets += 1;
            }
            _ => out.push(target),
        }
    }
    out
}
