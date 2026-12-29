// codechi:test rit
use super::extract_subject;

#[test]
fn extract_subject_returns_first_content_line() {
    let content = "# Heading\n\nThis is the first real line.\nAnd another.";
    let result = extract_subject(content, "notes.md");
    assert_eq!(result, "This is the first real line.");
}

#[test]
fn extract_subject_truncates_at_120_chars() {
    let long_line = "x".repeat(200);
    let content = format!("# Heading\n{long_line}");
    let result = extract_subject(&content, "notes.md");
    assert_eq!(result.len(), 120);
    assert_eq!(result, "x".repeat(120));
}

#[test]
fn extract_subject_truncates_at_120_grapheme_clusters() {
    let content = format!("# Heading\n{}", "🇯🇵".repeat(130));
    let result = extract_subject(&content, "notes.md");
    assert_eq!(result, "🇯🇵".repeat(120));
    assert_eq!(result.chars().count(), 240);
}

#[test]
fn extract_subject_falls_back_to_filename_stem_on_heading_only() {
    let content = "# Heading One\n## Heading Two\n### Heading Three";
    let result = extract_subject(content, "my-notes.md");
    assert_eq!(result, "my-notes");
}

#[test]
fn extract_subject_falls_back_to_filename_stem_on_empty_content() {
    let result = extract_subject("", "ideas.md");
    assert_eq!(result, "ideas");
}
