//! Validation of a token scorer's result against its request.

use crate::python_text::is_python_whitespace;
use super::token_score_result::TokenScoreResult;

pub(super) fn valid(output:&TokenScoreResult,text:&str)->bool {
    let mut bytes:Vec<usize>=text.char_indices().map(|(byte,_)|byte).collect();bytes.push(text.len());
    if output.covered_spans!=output.scores.iter().map(|score|score.span.clone()).collect::<Vec<_>>() {return false;}
    let mut previous=0;
    for (index,score) in output.scores.iter().enumerate() {
        let s=&score.span;
        if score.token_index!=index || !score.keep_score.is_finite() || !(0.0..=1.0).contains(&score.keep_score)
            || s.start_scalar<previous || s.end_scalar<=s.start_scalar || s.end_scalar>=bytes.len()
            || s.start_utf8_byte!=bytes[s.start_scalar] || s.end_utf8_byte!=bytes[s.end_scalar] {return false;}
        if !text[bytes[previous]..bytes[s.start_scalar]].chars().all(is_python_whitespace) {return false;}
        previous=s.end_scalar;
    }
    text[bytes[previous]..].chars().all(is_python_whitespace)
}
