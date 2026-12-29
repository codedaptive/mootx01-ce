// codechi:test zit
//! The regex class sections: every code point against the oracle's word and digit
//! class ranges.

use super::regex_class_check::check_regex_class;

use context_distill_lib::python_text::{py_digit, py_word_char};

#[test]
fn g16_regex_word_class() {
    check_regex_class("regex_word_class", py_word_char);
}

#[test]
fn g16_regex_digit_class() {
    check_regex_class("regex_digit_class", py_digit);
}
