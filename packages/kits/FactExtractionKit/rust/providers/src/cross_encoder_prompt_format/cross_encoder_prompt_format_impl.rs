//! `CrossEncoderPromptFormat`'s methods: its id and its sentence cut.
use super::CrossEncoderPromptFormat;
use crate::bonsai_judge_text::is_python_space;
use crate::cross_encoder_judge_text::{CROSS_ENCODER_PROMPT_FORMAT, CROSS_ENCODER_PROMPT_FORMAT_V2};

impl CrossEncoderPromptFormat {
    /// The format's `prompt_format` id. The id strings live in
    /// `cross_encoder_judge_text::CROSS_ENCODER_PROMPT_FORMAT` (v1) and
    /// `CROSS_ENCODER_PROMPT_FORMAT_V2` (v2); this match is the one mapping
    /// from format to id.
    pub fn id(self) -> &'static str {
        match self {
            Self::ChunkmaxV1 => CROSS_ENCODER_PROMPT_FORMAT,
            Self::ChunkmaxV2 => CROSS_ENCODER_PROMPT_FORMAT_V2,
        }
    }

    /// One line cut as the format's `re.split` cuts it: after `.`, `!` or `?`
    /// at a run of Python white space, and (v2) after a full-width ender at a
    /// run of zero or more; each ender stays on its piece and the runs are
    /// dropped. Pieces are not stripped here.
    pub(crate) fn cut_line(self, line: &str) -> Vec<&str> {
        let mut pieces = Vec::new();
        let mut start = 0;
        let mut chars = line.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            let full_width = self == Self::ChunkmaxV2 && matches!(c, '\u{3002}' | '\u{FF01}' | '\u{FF1F}' | '\u{FF1B}');
            let spaced = matches!(c, '.' | '!' | '?') && chars.peek().is_some_and(|&(_, next)| is_python_space(next));
            if !full_width && !spaced {
                continue;
            }
            pieces.push(&line[start..at + c.len_utf8()]);
            start = at + c.len_utf8();
            while let Some(&(next, space)) = chars.peek().filter(|(_, next)| is_python_space(*next)) {
                start = next + space.len_utf8();
                chars.next();
            }
        }
        pieces.push(&line[start..]);
        pieces
    }
}

#[cfg(test)]
#[path = "cross_encoder_prompt_format_impl_tests.rs"]
mod tests;
