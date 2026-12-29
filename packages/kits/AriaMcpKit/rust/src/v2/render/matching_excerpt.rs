use super::{compact_text, V2_COMPACT_TEXT_SCALAR_LIMIT, V2_EXCERPT_LEAD_SCALARS};

/// The search row's excerpt: the passage of `content` that matched `query`,
/// not the head of the record (a reader that saw the record's opening turn
/// skipped the top-ranked memory whose answer sat later in the same record;
/// the excerpt is a breadcrumb into the memory, the rank is the computed
/// match).
///
/// Deterministic and byte-identical across ports. Query terms are the
/// ASCII-lowercased alphanumeric runs of `query` of three scalars or more,
/// distinct, in order. Every occurrence of a term in the ASCII-lowercased
/// content is an anchor; the anchor whose following 512-scalar window holds
/// the most distinct terms wins, the earliest on ties. The excerpt is the
/// 512-scalar window that starts [`V2_EXCERPT_LEAD_SCALARS`] before the
/// anchor (clamped to the record), prefixed with "…" and shortened by one
/// scalar when it does not start at the head, so the row stays within the
/// frozen 512-scalar compact form. No term found, or no query: the head, as
/// [`compact_text`] renders it. ASCII-only lowercasing keeps scalar offsets
/// identical between the folded and the original text.
pub fn matching_excerpt(content: &str, query: Option<&str>) -> String {
    let scalars: Vec<char> = content.chars().collect();
    if scalars.len() <= V2_COMPACT_TEXT_SCALAR_LIMIT {
        return content.to_owned();
    }
    let Some(query) = query else { return compact_text(content) };
    let folded: Vec<char> = scalars.iter().map(|c| c.to_ascii_lowercase()).collect();
    let mut terms: Vec<Vec<char>> = Vec::new();
    for run in query.split(|c: char| !c.is_alphanumeric()) {
        if run.chars().count() < 3 { continue; }
        let term: Vec<char> = run.chars().map(|c| c.to_ascii_lowercase()).collect();
        if !terms.contains(&term) { terms.push(term); }
    }
    if terms.is_empty() {
        return compact_text(content);
    }
    // Every occurrence of every term: (position, term index).
    let mut hits: Vec<(usize, usize)> = Vec::new();
    for (ti, term) in terms.iter().enumerate() {
        let n = term.len();
        if n > folded.len() { continue; }
        for pos in 0..=(folded.len() - n) {
            if folded[pos..pos + n] == term[..] {
                hits.push((pos, ti));
            }
        }
    }
    if hits.is_empty() {
        return compact_text(content);
    }
    hits.sort();
    let mut best: Option<(usize, usize)> = None; // (distinct terms in window, anchor)
    for &(anchor, _) in &hits {
        let end = anchor + V2_COMPACT_TEXT_SCALAR_LIMIT;
        let mut seen = vec![false; terms.len()];
        for &(pos, ti) in &hits {
            if pos >= anchor && pos < end { seen[ti] = true; }
        }
        let distinct = seen.iter().filter(|s| **s).count();
        match best {
            Some((score, _)) if score >= distinct => {}
            _ => best = Some((distinct, anchor)),
        }
    }
    let (_, anchor) = best.expect("at least one hit");
    let start = anchor.saturating_sub(V2_EXCERPT_LEAD_SCALARS)
        .min(scalars.len().saturating_sub(V2_COMPACT_TEXT_SCALAR_LIMIT));
    if start == 0 {
        return scalars[..V2_COMPACT_TEXT_SCALAR_LIMIT].iter().collect();
    }
    let mut out = String::from("\u{2026}");
    out.extend(scalars[start..start + V2_COMPACT_TEXT_SCALAR_LIMIT - 1].iter());
    out
}
