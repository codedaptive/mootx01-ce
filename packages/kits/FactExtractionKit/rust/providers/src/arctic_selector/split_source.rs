//! The selector span split.
use super::MAXIMUM_SPAN_BUDGET;
use fact_extraction_kit::FactTemplateSourceSpan;
use tokenizers::Tokenizer;

/// The selector span split (rule `SPAN_RULE_VERSION`). Swift
/// `RuntimeArcticFactSelector.splitSource` is the rule and this port follows it
/// exactly; the shared vector is `Tests/Conformance/arctic_span_split_v2.json`,
/// written from the reference generator, `shared/common/spans.py` `split`.
///
/// Works over Unicode scalars (`char`s). From each start the end is the longest
/// prefix whose content tokens (`encode(_, false)`, so no `[CLS]`/`[SEP]`)
/// number at most `limit` (`longest_fitting_end`). When that end is before the
/// end of the text, it moves back to just after the last `\n`, or the last
/// ASCII `.`, `!` or `?` whose next scalar (which may lie past the window) is
/// whitespace, provided the span up to that boundary also fits; a boundary whose
/// span would be over the budget is skipped for the next earlier one.
/// `char::is_whitespace` is the same set as Swift's
/// `CharacterSet.whitespacesAndNewlines` (Zs, Zl, Zp, U+0009..U+000D, U+0085).
/// With no boundary that fits the end is kept, so an overlong sentence splits
/// mid-word at an exact scalar offset. Every span fits: its end was counted.
///
/// Errors when `limit` is outside 1..=2046, when no prefix from a start fits the
/// budget, or when the tokenizer fails to encode a prefix (its message is
/// returned).
pub(crate) fn split_source(
    tokenizer: &Tokenizer,
    text: &str,
    limit: usize,
) -> Result<Vec<FactTemplateSourceSpan>, String> {
    if limit == 0 || limit > MAXIMUM_SPAN_BUDGET {
        return Err("invalid selector token budget".into());
    }
    let scalars: Vec<char> = text.chars().collect();
    let slice = |a: usize, b: usize| scalars[a..b].iter().collect::<String>();
    let fits = |a: usize, b: usize| -> Result<bool, String> {
        Ok(tokenizer.encode(slice(a, b), false).map_err(|e| e.to_string())?.len() <= limit)
    };
    let n = scalars.len();
    let mut result = Vec::new();
    let mut start = 0;
    while start < n {
        let mut end = longest_fitting_end(&scalars, start, limit, |e| fits(start, e))?;
        if end == start {
            return Err("selector cannot split source".into());
        }
        if end < n {
            // Prefer a sentence boundary that fits; an overlong sentence uses the exact source prefix.
            for i in (start..end).rev() {
                let boundary = scalars[i] == '\n'
                    || (matches!(scalars[i], '.' | '!' | '?')
                        && i + 1 < n
                        && scalars[i + 1].is_whitespace());
                if boundary && fits(start, i + 1)? {
                    end = i + 1;
                    break;
                }
            }
        }
        result.push(FactTemplateSourceSpan {
            text: slice(start, end),
            start_scalar: start,
            end_scalar: end,
        });
        start = end;
    }
    Ok(result)
}

/// The scalars after which, or before which, the BERT pre-tokenizer always cuts
/// and the normalizer keeps the cut: ASCII space, tab, `\n`, `\r`. A deliberate
/// subset of the tokenizer's whitespace (it adds the other Zs scalars), so an
/// end next to one of these is a cut whatever the text holds.
const TOKEN_CUTS: [char; 4] = [' ', '\t', '\n', '\r'];

/// The largest end in `start + 1..=scalars.len()` for which `fits(end)`, or
/// `start` when none does; the model lab's reference implementation,
/// `shared/common/spans.py` `longest_fitting_end`, the Swift twin
/// `RuntimeArcticFactSelector.longestFittingEnd`.
///
/// Exact without assuming the count grows with the prefix. At a cut (an end
/// next to a `TOKEN_CUTS` scalar, or the end of the text) the normalizer and
/// pre-tokenizer work scalar by scalar and split there, so the tokens of any
/// longer prefix begin with the tokens up to the cut: over cuts the count never
/// falls, and every end at or after a cut that does not fit does not fit
/// either. So: binary search the cuts for the last one that fits; the next cut
/// does not, so only the ends strictly between them (inside one run without a
/// cut) can beat it; scan those downward and take the first that fits. Every
/// answer is a real count.
///
/// The search window starts at about three times a span's scalars at the limit
/// (`16 * limit + 64`) and doubles while its last cut still fits, so a long text
/// is never tokenized whole from every start.
fn longest_fitting_end(
    scalars: &[char],
    start: usize,
    limit: usize,
    mut fits: impl FnMut(usize) -> Result<bool, String>,
) -> Result<usize, String> {
    let n = scalars.len();
    let is_cut =
        |end: usize| end == n || TOKEN_CUTS.contains(&scalars[end - 1]) || TOKEN_CUTS.contains(&scalars[end]);
    let mut window = 16 * limit + 64;
    let last = loop {
        let mut last = n.min(start + window);
        while !is_cut(last) {
            last += 1;
        }
        if last == n || !fits(last)? {
            break last;
        }
        window *= 2;
    };
    if last == n && fits(n)? {
        return Ok(n);
    }
    // The cuts before `last`, then `last`, which does not fit.
    let mut cuts: Vec<usize> = (start + 1..last).filter(|&e| is_cut(e)).collect();
    cuts.push(last);
    let (mut low, mut high, mut best) = (0isize, cuts.len() as isize - 1, -1isize);
    while low <= high {
        let mid = (low + high) / 2;
        if fits(cuts[mid as usize])? {
            best = mid;
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }
    let fitting = if best >= 0 { cuts[best as usize] } else { start };
    for end in (fitting + 1..cuts[(best + 1) as usize]).rev() {
        if fits(end)? {
            return Ok(end);
        }
    }
    Ok(fitting)
}
