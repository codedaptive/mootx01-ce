/// The FDC code grammar: a dependency-free pure-string check.
///
/// Rule: three ASCII digits, optionally followed by a dot and one to eight
/// ASCII digits. Matches `lattice_lib::is_well_formed`.
pub struct LatticeCodeGrammar;

#[cfg(test)]
mod lattice_code_grammar_tests;
