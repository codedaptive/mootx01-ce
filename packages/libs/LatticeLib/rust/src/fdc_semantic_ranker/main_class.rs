// fdc_semantic_ranker/main_class.rs — main_class, a code's main-class ancestor.

use crate::fdc_frame::FdcFrame;

pub(super) fn main_class(code: &str, frame: &FdcFrame) -> String {
    if is_main_class(code) {
        return code.to_owned();
    }
    frame
        .ancestors(code)
        .into_iter()
        .rev()
        .find(|ancestor| is_main_class(ancestor))
        .unwrap_or_else(|| "000".to_owned())
}

fn is_main_class(code: &str) -> bool {
    let bytes = code.as_bytes();
    bytes.len() == 3 && bytes.iter().all(u8::is_ascii_digit) && bytes[1] == b'0' && bytes[2] == b'0'
}
