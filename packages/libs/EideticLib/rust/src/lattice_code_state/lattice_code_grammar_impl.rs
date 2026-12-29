use super::LatticeCodeGrammar;

impl LatticeCodeGrammar {
    /// Maximum digits permitted after the decimal point. Changing this
    /// changes which codes are accepted; a test pins it at 8.
    pub const MAX_EXTENSION_DIGITS: usize = 8;

    /// True if `code` matches the FDC grammar: three ASCII digits
    /// optionally followed by a dot and up to eight ASCII digits.
    pub fn is_well_formed(code: &str) -> bool {
        let mut parts = code.splitn(2, '.');
        let integer_part = match parts.next() {
            Some(p) => p,
            None => return false,
        };

        if integer_part.len() != 3 || !integer_part.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }

        match parts.next() {
            None => true,
            Some(ext) => {
                !ext.is_empty()
                    && ext.len() <= Self::MAX_EXTENSION_DIGITS
                    && ext.bytes().all(|b| b.is_ascii_digit())
            }
        }
    }
}
