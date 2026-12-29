// Oracle shape expectations for the four-turn dialogue in the whitespace-parity tests.

// MARK: - Oracle expectations

/// Oracle scores for the four-turn dialogue, identical across all lead-in variants.
let oracleDialogueScores: [String: Int] = [
    "dialogue": 17, "timeline": 0, "outline": 0, "entity_dense": 0, "prose": 4,
]

/// Oracle features for the four-turn dialogue with a one-character lead-in on each line.
let oracleDialogueFeatures: [String: Int] = [
    "chars": 56,
    "lines": 4,
    "tag_lines": 4,
    "distinct_tags": 2,
    "known_speaker_lines": 4,
    "tag_line_pct": 100,
    "top2_tag_pct": 100,
    "tag_switch_pct": 100,
    "date_lead_lines": 0,
    "date_lead_pct": 0,
    "bullet_lines": 0,
    "bullet_line_pct": 0,
    "heading_lines": 0,
    "pipe_parts": 1,
    "pipe_date_parts": 0,
    "date_mentions": 0,
    "number_mentions": 0,
    "email_mentions": 0,
    "average_line_chars": 14,
]
