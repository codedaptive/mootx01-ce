//! `classify_record`: record topology classification.
//! Over 150 lines: one function, kept whole: splitting it would change its logic.

use std::collections::HashMap;
use crate::python_text::{py_splitlines, py_strip};
use super::known_speakers::KNOWN_SPEAKERS;
use super::shape_decision::ShapeDecision;
use super::count_date_any::count_date_any;
use super::count_email::count_email;
use super::count_number_any::count_number_any;
use super::pct::pct;
use super::scan_bullet_lead::scan_bullet_lead;
use super::scan_date_lead::scan_date_lead;
use super::scan_heading_lead::scan_heading_lead;
use super::scan_tag_line::scan_tag_line;
use super::split_pipe_parts::split_pipe_parts;

/// Classify record topology without using corpus or outcome knowledge.
///
/// Direct port of Python's `classify_record(content: str) -> ShapeDecision`
/// in `record_shape_classifier.py`. All feature names, score names,
/// threshold values, and label sets are preserved verbatim.
///
/// Unicode index unit: Python `len(content)` counts code points; Rust
/// mirrors this with `content.chars().count()`.
///
/// No randomness, no `Date::now()`, no external state. Purely functional.
pub fn classify_record(content: &str) -> ShapeDecision {
    // Python splitlines recognizes CRLF as one boundary and all eleven
    // line separators; U+001F is whitespace, but is not a line boundary.
    let chars: Vec<char> = content.chars().collect();
    let lines: Vec<String> = py_splitlines(&chars).into_iter()
        .filter(|line| !py_strip(line).is_empty())
        .map(|line| line.iter().collect())
        .collect();
    let line_count = lines.len().max(1) as i64;

    // --- Tag-line scan ---
    let mut tags: Vec<String> = Vec::new();
    let mut known_speaker_lines: i64 = 0;

    for line in &lines {
        if let Some(tag) = scan_tag_line(line) {
            // tag.startswith("speaker ") mirrors Python's str.startswith("speaker ")
            // (note: trailing space means "speaker 1", "speaker a", etc. match;
            // "speakers" does not because there's no space after "speaker").
            if KNOWN_SPEAKERS.iter().any(|&s| s == tag)
                || tag.starts_with("speaker ")
            {
                known_speaker_lines += 1;
            }
            tags.push(tag);
        }
    }

    // --- Tag statistics ---
    // tag_counts: Counter(tags) — count occurrences of each unique tag.
    let mut tag_counts: HashMap<String, i64> = HashMap::new();
    for tag in &tags {
        *tag_counts.entry(tag.clone()).or_insert(0) += 1;
    }

    // top2_tag_lines: sum of counts for the top-2 most frequent tags.
    // Mirrors Python's: sum(count for _, count in tag_counts.most_common(2))
    // Ties in count are arbitrary in Python; for the sum we don't care about
    // which specific tags are top-2, only the two largest counts.
    let mut count_vals: Vec<i64> = tag_counts.values().cloned().collect();
    count_vals.sort_unstable_by(|a, b| b.cmp(a)); // descending
    let top2_tag_lines: i64 = count_vals.iter().take(2).sum();

    // tag_switches: number of adjacent (prev, next) tag pairs where tags differ.
    // Mirrors Python: sum(1 for left, right in zip(tags, tags[1:]) if left != right)
    let tag_switches: i64 = tags
        .windows(2)
        .filter(|w| w[0] != w[1])
        .count() as i64;

    // --- Line-pattern counts ---
    let date_lead_lines: i64 = lines.iter().filter(|l| scan_date_lead(l)).count() as i64;
    let bullet_lines: i64 = lines.iter().filter(|l| scan_bullet_lead(l)).count() as i64;
    let heading_lines: i64 = lines.iter().filter(|l| scan_heading_lead(l)).count() as i64;

    // --- Pipe-part analysis ---
    let parts = split_pipe_parts(content);
    let pipe_parts: i64 = parts.len() as i64;
    let pipe_date_parts: i64 = parts
        .iter()
        .filter(|p| scan_date_lead(p))
        .count() as i64;

    // --- Whole-content counters ---
    let date_mentions: i64 = count_date_any(content);
    let number_mentions: i64 = count_number_any(content);
    let email_mentions: i64 = count_email(content);

    // --- average_line_chars ---
    // Divides the total code-point length by the non-empty line count (not a per-line average).
    let chars_count: i64 = content.chars().count() as i64;
    let average_line_chars: i64 = chars_count / line_count;

    // --- Features dict ---
    // Key insertion order matches Python's dict literal for readability;
    // serde_json::Value comparison is order-independent.
    let tag_count_i64 = tags.len() as i64;
    let tag_max_denominator = if tag_count_i64 > 1 { tag_count_i64 - 1 } else { 1 };

    let mut features: HashMap<String, i64> = HashMap::new();
    features.insert("chars".into(), chars_count);
    features.insert("lines".into(), lines.len() as i64);
    features.insert("tag_lines".into(), tag_count_i64);
    features.insert("distinct_tags".into(), tag_counts.len() as i64);
    features.insert("known_speaker_lines".into(), known_speaker_lines);
    features.insert("tag_line_pct".into(), pct(tag_count_i64, line_count));
    features.insert("top2_tag_pct".into(), pct(top2_tag_lines, tag_count_i64));
    features.insert("tag_switch_pct".into(), pct(tag_switches, tag_max_denominator));
    features.insert("date_lead_lines".into(), date_lead_lines);
    features.insert("date_lead_pct".into(), pct(date_lead_lines, line_count));
    features.insert("bullet_lines".into(), bullet_lines);
    features.insert("bullet_line_pct".into(), pct(bullet_lines, line_count));
    features.insert("heading_lines".into(), heading_lines);
    features.insert("pipe_parts".into(), pipe_parts);
    features.insert("pipe_date_parts".into(), pipe_date_parts);
    features.insert("date_mentions".into(), date_mentions);
    features.insert("number_mentions".into(), number_mentions);
    features.insert("email_mentions".into(), email_mentions);
    features.insert("average_line_chars".into(), average_line_chars);

    // --- Scores ---
    // Thresholds and increments are verbatim from record_shape_classifier.py.
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert("dialogue".into(), 0);
    scores.insert("timeline".into(), 0);
    scores.insert("outline".into(), 0);
    scores.insert("entity_dense".into(), 0);
    scores.insert("prose".into(), 0);

    // --- Dialogue scoring ---
    if tag_count_i64 >= 4 {
        *scores.get_mut("dialogue").unwrap() += 5;
    }
    if features["tag_line_pct"] >= 25 {
        *scores.get_mut("dialogue").unwrap() += 2;
    }
    if features["top2_tag_pct"] >= 60 {
        *scores.get_mut("dialogue").unwrap() += 4;
    }
    if features["tag_switch_pct"] >= 50 {
        *scores.get_mut("dialogue").unwrap() += 2;
    }
    if known_speaker_lines >= 2 {
        *scores.get_mut("dialogue").unwrap() += 4;
    }

    // --- Timeline scoring ---
    if date_lead_lines >= 3 {
        *scores.get_mut("timeline").unwrap() += 7;
    }
    if features["date_lead_pct"] >= 25 {
        *scores.get_mut("timeline").unwrap() += 4;
    }
    if pipe_date_parts >= 3 {
        *scores.get_mut("timeline").unwrap() += 5;
    }
    if date_mentions >= 5 {
        *scores.get_mut("timeline").unwrap() += 2;
    }

    // --- Outline scoring ---
    if bullet_lines >= 3 {
        *scores.get_mut("outline").unwrap() += 7;
    }
    if features["bullet_line_pct"] >= 20 {
        *scores.get_mut("outline").unwrap() += 4;
    }
    if heading_lines >= 2 {
        *scores.get_mut("outline").unwrap() += 4;
    }
    if pipe_parts >= 5 {
        *scores.get_mut("outline").unwrap() += 3;
    }

    // --- Entity-dense scoring ---
    let scalar_mentions = date_mentions + number_mentions + email_mentions;
    if scalar_mentions >= 8 {
        *scores.get_mut("entity_dense").unwrap() += 5;
    }
    // scalar_mentions * 1000 // max(1, len(content)) >= 3
    // Python //: floor division. For non-negative values, equals Rust /.
    let content_len = chars_count.max(1);
    if scalar_mentions * 1000 / content_len >= 3 {
        *scores.get_mut("entity_dense").unwrap() += 3;
    }
    if email_mentions > 0 {
        *scores.get_mut("entity_dense").unwrap() += 2;
    }

    // --- Prose scoring ---
    if (lines.len() as i64) <= 4 {
        *scores.get_mut("prose").unwrap() += 4;
    }
    if average_line_chars >= 120 {
        *scores.get_mut("prose").unwrap() += 3;
    }
    if tags.is_empty() && date_lead_lines == 0 && bullet_lines == 0 {
        *scores.get_mut("prose").unwrap() += 4;
    }

    // --- Label selection ---
    // active: labels whose score >= 6
    let mut active: Vec<String> = scores
        .iter()
        .filter(|(_, &s)| s >= 6)
        .map(|(k, _)| k.clone())
        .collect();

    // structural: subset of active that are in {dialogue, timeline, outline}
    let structural: Vec<&str> = ["dialogue", "timeline", "outline"]
        .iter()
        .filter(|&&l| active.iter().any(|a| a == l))
        .cloned()
        .collect();

    // If no label scored >= 6, default to prose
    if active.is_empty() {
        active.push("prose".into());
    }

    // ranked: active sorted by (-score, label_alpha)
    // Mirrors Python: sorted(active, key=lambda label: (-scores[label], label))
    active.sort_by(|a, b| {
        let sa = scores[a];
        let sb = scores[b];
        // Sort descending by score, then ascending alphabetically
        sb.cmp(&sa).then_with(|| a.cmp(b))
    });
    let ranked = active; // renamed for clarity

    // primary and labels
    let (primary, labels) = if structural.len() >= 2 {
        let mut lbls = vec!["hybrid".to_string()];
        lbls.extend(ranked.iter().cloned());
        ("hybrid".to_string(), lbls)
    } else {
        let p = ranked[0].clone();
        (p, ranked.clone())
    };

    // --- Confidence margin ---
    // ordered_scores[0] - ordered_scores[1]
    // Mirrors Python: `ordered_scores = sorted(scores.values(), reverse=True)
    //                  margin = ordered_scores[0] - ordered_scores[1]`
    let mut ordered: Vec<i32> = scores.values().cloned().collect();
    ordered.sort_unstable_by(|a, b| b.cmp(a));
    let confidence_margin = ordered[0] - ordered[1];

    ShapeDecision {
        primary,
        labels,
        scores,
        features,
        confidence_margin,
    }
}
