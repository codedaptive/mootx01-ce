//! `scan_by_name`: a scanner looked up by its Python pattern name.

use super::scanner_match::ScannerMatch;
use super::scan_assistant_boilerplate_re::scan_assistant_boilerplate_re;
use super::scan_bold_heading_re::scan_bold_heading_re;
use super::scan_capitalized_re::scan_capitalized_re;
use super::scan_date_re::scan_date_re;
use super::scan_diagram_re::scan_diagram_re;
use super::scan_dialogue_filler_only_re::scan_dialogue_filler_only_re;
use super::scan_embedded_user_fact_re::scan_embedded_user_fact_re;
use super::scan_fence_open_re::scan_fence_open_re;
use super::scan_field_line_re::scan_field_line_re;
use super::scan_greeting_only_re::scan_greeting_only_re;
use super::scan_greeting_prefix_re::scan_greeting_prefix_re;
use super::scan_initial_draft_marker_re::scan_initial_draft_marker_re;
use super::scan_inline_numbered_re::scan_inline_numbered_re;
use super::scan_list_marker_re::scan_list_marker_re;
use super::scan_markdown_heading_re::scan_markdown_heading_re;
use super::scan_number_re::scan_number_re;
use super::scan_operative_re::scan_operative_re;
use super::scan_pipe_split_re::scan_pipe_split_re;
use super::scan_polarity_only_re::scan_polarity_only_re;
use super::scan_quantity_value_re::scan_quantity_value_re;
use super::scan_revision_marker_re::scan_revision_marker_re;
use super::scan_table_separator_re::scan_table_separator_re;
use super::scan_trailer_re::scan_trailer_re;
use super::scan_transform_followup_re::scan_transform_followup_re;
use super::scan_turn_filler_re::scan_turn_filler_re;
use super::scan_word_re::scan_word_re;

/// Run the scanner for the named pattern and return all matches.
///
/// `name` must be one of the 26 pattern constants from
/// `distill_plus_converter.py`.  Returns `None` if the name is
/// unrecognised.
pub fn scan_by_name(name: &str, text: &str) -> Option<Vec<ScannerMatch>> {
    Some(match name {
        "TRAILER_RE"               => scan_trailer_re(text),
        "PIPE_SPLIT_RE"            => scan_pipe_split_re(text),
        "INLINE_NUMBERED_RE"       => scan_inline_numbered_re(text),
        "LIST_MARKER_RE"           => scan_list_marker_re(text),
        "WORD_RE"                  => scan_word_re(text),
        "NUMBER_RE"                => scan_number_re(text),
        "DATE_RE"                  => scan_date_re(text),
        "CAPITALIZED_RE"           => scan_capitalized_re(text),
        "GREETING_PREFIX_RE"       => scan_greeting_prefix_re(text),
        "GREETING_ONLY_RE"         => scan_greeting_only_re(text),
        "DIALOGUE_FILLER_ONLY_RE"  => scan_dialogue_filler_only_re(text),
        "REVISION_MARKER_RE"       => scan_revision_marker_re(text),
        "INITIAL_DRAFT_MARKER_RE"  => scan_initial_draft_marker_re(text),
        "OPERATIVE_RE"             => scan_operative_re(text),
        "TURN_FILLER_RE"           => scan_turn_filler_re(text),
        "ASSISTANT_BOILERPLATE_RE" => scan_assistant_boilerplate_re(text),
        "EMBEDDED_USER_FACT_RE"    => scan_embedded_user_fact_re(text),
        "FENCE_OPEN_RE"            => scan_fence_open_re(text),
        "MARKDOWN_HEADING_RE"      => scan_markdown_heading_re(text),
        "BOLD_HEADING_RE"          => scan_bold_heading_re(text),
        "FIELD_LINE_RE"            => scan_field_line_re(text),
        "TABLE_SEPARATOR_RE"       => scan_table_separator_re(text),
        "DIAGRAM_RE"               => scan_diagram_re(text),
        "POLARITY_ONLY_RE"         => scan_polarity_only_re(text),
        "TRANSFORM_FOLLOWUP_RE"    => scan_transform_followup_re(text),
        "QUANTITY_VALUE_RE"        => scan_quantity_value_re(text),
        _                          => return None,
    })
}
