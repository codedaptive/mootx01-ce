//! Rust twins of Tests/ContextDistillLibTests/G16BehaviourTests.swift.
//!
//! Word boundaries follow Python str.split() and re.finditer(r"\S+"), as in
//! Tests/ContextDistillLibTests/Oracle/gen_g16_vectors.py whitespace_case. There is
//! no learned-compression Python oracle, so expected values are hand-derived from
//! those boundaries. The joined text keeps the source gap between adjacent kept
//! words, separates non-adjacent ones with " … " (or "\n…\n" when the gap contains
//! a newline), and drops text before the first and after the last kept word.

mod support;

mod python_whitespace;
