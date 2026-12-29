//! `CONFUSABLE_KEY_SCALARS`: the chars refused in any received key.

/// The chars refused in any received key (rule 2). They are the only scalars
/// whose canonical decomposition is all ASCII (KELVIN SIGN to `K`, GREEK
/// QUESTION MARK to `;`, GREEK VARIA to the grave accent), so they are the only
/// way a non-ASCII key equals an ASCII field name under canonical equivalence.
/// The no-Unicode-tables rule is waived for these three only, by ruling.
pub(crate) const CONFUSABLE_KEY_SCALARS: [char; 3] = ['\u{212A}', '\u{037E}', '\u{1FEF}'];
