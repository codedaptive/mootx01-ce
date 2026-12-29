use crate::bonsai_judge_text::python_strip;
use crate::cross_encoder_prompt_format::CrossEncoderPromptFormat;

/// `checker_text.split_sentences` for `format`: each `\n`-separated line cut
/// into sentences (`CrossEncoderPromptFormat::cut_line`), each piece stripped
/// as Python strips it and empties dropped, with a `"\n"` item between lines;
/// no items when nothing but those `"\n"` items is left.
pub fn split_sentences(text: &str, format: CrossEncoderPromptFormat) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.split('\n') {
        out.extend(format.cut_line(line).into_iter().map(python_strip).filter(|s| !s.is_empty()).map(str::to_owned));
        out.push("\n".to_owned());
    }
    out.pop();
    if out.iter().all(|s| s == "\n") {
        return Vec::new();
    }
    out
}
