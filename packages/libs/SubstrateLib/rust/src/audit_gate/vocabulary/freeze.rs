use crate::audit_gate::{basis, FieldSlot, VocabularyError};
use super::Vocabulary;

/// Validate a proposed consumer union and freeze it, or reject. Run
/// once at instantiation, before any data exists.
pub fn freeze(proposed: Vec<FieldSlot>) -> Result<Vocabulary, VocabularyError> {
    // 1. width-sane + enumerated values fit
    for s in &proposed {
        if s.width == 0 || (s.shift + s.width) > 64 {
            return Err(VocabularyError::MalformedWidth(s.label.clone()));
        }
        for v in &s.legal_values {
            if *v < 0 || *v >= s.capacity() {
                return Err(VocabularyError::ValueExceedsWidth(s.label.clone(), *v));
            }
        }
    }
    // 2. no basis collision
    for s in &proposed {
        for b in basis() {
            if b.column == s.column && (b.bit_mask() & s.bit_mask()) != 0 {
                return Err(VocabularyError::BasisCollision(s.label.clone()));
            }
        }
    }
    // 3. no union-internal overlap
    for i in 0..proposed.len() {
        for j in (i + 1)..proposed.len() {
            let (a, b) = (&proposed[i], &proposed[j]);
            if a.column == b.column && (a.bit_mask() & b.bit_mask()) != 0 {
                return Err(VocabularyError::Overlap(a.label.clone(), b.label.clone()));
            }
        }
    }
    Ok(Vocabulary { union: proposed })
}
