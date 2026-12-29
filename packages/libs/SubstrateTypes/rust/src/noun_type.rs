//! NounType enumerates the eight noun categories a substrate row can hold,
//! per cookbook §2 (§2.1 plus §2.6 AmbientSample). Raw values are wire-stable
//! and must never be renumbered.

/// Noun category of a substrate row. Discriminants are the wire values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum NounType {
    /// Drawer row (raw value 0).
    Drawer = 0,
    /// Tunnel row (raw value 1).
    Tunnel = 1,
    /// Knowledge-graph fact row (raw value 2).
    KGFact = 2,
    /// Diary entry row (raw value 3).
    DiaryEntry = 3,
    /// Proposal row (raw value 4).
    Proposal = 4,
    /// Association row (raw value 5).
    Association = 5,
    /// Learned-reference row (raw value 6).
    LearnedReference = 6,
    /// Ambient-sample row (raw value 7).
    AmbientSample = 7,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_values_are_wire_stable() {
        assert_eq!(NounType::Drawer as u8, 0);
        assert_eq!(NounType::Tunnel as u8, 1);
        assert_eq!(NounType::KGFact as u8, 2);
        assert_eq!(NounType::DiaryEntry as u8, 3);
        assert_eq!(NounType::Proposal as u8, 4);
        assert_eq!(NounType::Association as u8, 5);
        assert_eq!(NounType::LearnedReference as u8, 6);
        assert_eq!(NounType::AmbientSample as u8, 7);
    }
}
